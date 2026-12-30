---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-30T14:07:57+00:00
head: 5f522ead5cf2dc9d37d7d0174f14ec6dbc6dbb66
round: 3
next_id: 15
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
| R-13 | verify | blocker | in-change | A reload applies its world edits one after the other, and a world enters the to_connect set only when its own connect starts. A listed, disconnected world whose autoconnect the reload turns on, and whose edit waits behind the slow password read of an earlier world, is not in the set. A restart then records it as down, so the new server keeps it down. The new sentence says that a world that the server was about to connect by itself counts as not disconnected. | specs/server-process/spec.md > Requirement: A restart brings the worlds back — "A world that the server was about to connect by itself SHALL count as not disconnected." | This change alters no behavior, so correct the text: add this input to Not covered of design.md (a world whose autoconnect a running reload turned on, and whose connect did not start yet), or narrow the sentence to a world whose connect at the start, after an add or in a reload has begun. A code fix, which adds each such world to the owed set before the loop of the edits, belongs in its own change. |  | scope? beyond-scope 0.61; severity? should-fix 0.61 | unmet-requirement |
| R-14 | verify | blocker | in-change | the requirement 'A restart brings the worlds back' is PARTIAL: All seven scenarios hold and have a test. One sentence says more than the code does: "A world that the server was about to connect by itself SHALL count as not disconnected." Input with the wrong result: one mu config reload adds alpha/aria with autoconnect and a slow password, and turns autoconnect on for the listed, disconnected world beta/bryn. During the read of alpha/aria the user runs mu server restart. The reload would connect beta/bryn next, but the record has it as down, so the new server keeps it disconnected. Not covered of design.md does not list this input. | review > requirement — "A restart brings the worlds back" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |

## Repeats

None.

## Accepted

| id | severity | disposition | reason | ticket |
|---|---|---|---|---|
| R-9 | should-fix | accepted | The owner wants a requirement that a reader understands with no other requirement, so the new requirement states the name rule itself. |  |

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | fae3404a0e3aae5020f9ae31b6d96e8c282f46d2 | 4e971051b60095e5e0605441866f19fa3bb53bb7965e32fb45a5c5d3d126f517 | b06fb5c32a01 | changes-requested | 12 | 0 | 0 | 0 |  |
| 2 | plan | check | 3d208c033f3bb7a258eebdb7e3f7d1bfc3c4ebc1 | 102f18685b1159e6535d3da3ec0afdc114958a3d50099f2907b92b2c1913a9c5 | ca2256699971 | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | 5f522ead5cf2dc9d37d7d0174f14ec6dbc6dbb66 | c32e8742c810516e0ca9a64973d5b55ae4491b1d655bc5ef6c8b4d9046829ae4 | ca2256699971 | changes-requested | 2 | 0 | 0 | 11 |  |

## Judge

judge: 2 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| mu config show prints the defaults of a table that the server does not send | MET | crates/mu-cli/src/config_verb.rs:81 — "Ok(crate::print(VERB, &render(&reply)))"; crates/mu-cli/src/config_verb.rs:178 — "\|\| rules.idle_minutes.get().into(),"; crates/mu-cli/src/config_verb.rs:182 — "seen.map_or(rules.terminal_focus, \|seen\| seen.terminal_focus),"; crates/mu-cli/src/config_verb.rs:185 — "dividers.map_or(kinds.date, \|sent\| sent.date),"; crates/mu-cli/src/config_verb.rs:188 — "dividers.map_or(kinds.reconnect, \|sent\| sent.reconnect),"; crates/mu-cli/src/config_verb.rs:208 — ".map_or("default", String::as_str)"; crates/mu-cli/src/config_verb.rs:305 — ""seen.idle-minutes = 10 # default\\n","; crates/mu-cli/src/config_verb.rs:310 — "assert!(text.contains(line), "{line}: {text}");"; crates/mu-cli/src/config_verb.rs:328 — ""time-dividers.date = true # default\\n"," |  | 3 |
| A restored journal has the identity of its backup | MET | crates/mu-core/src/journal/file.rs:1683 — "let started = make_new(&new, head.journal_id, head.created_ms).and_then(\|conn\| {"; crates/mu-core/src/journal/file.rs:1866 — "Inner::insert(&self.conn, event, key, fresh, origin, &hash).map_err(self.sqlite())?;"; crates/mu-core/src/journal/migrate.rs:616 — "let key = known.unwrap_or_else(Ulid::generate);"; crates/mu-cli/tests/journal_backup.rs:431 — "assert_eq!((new["seq"].as_u64(), &new["world_key"]), (Some(6), &key));"; crates/mu-cli/tests/journal_backup.rs:395 — "assert_eq!((hello.journal_id, hello.last_seq >= 8), (id, true));"; crates/mu-core/src/journal/file.rs:2970 — "assert_eq!(backup_of(&path), (head, stored));" |  | 3 |
| A restore refuses a backup that fails its check | MET | crates/mu-cli/src/backup_format.rs:219 — "let event: EventLine = serde_json::from_str(text).map_err(\|error\| bad(reason(&error)))?;"; crates/mu-cli/src/backup_format.rs:230 — ""the line has no world_key, which each line of the version 2 holds".to_owned(),"; crates/mu-core/src/journal/file.rs:1842 — "if computed != stored.hash {"; crates/mu-core/src/journal/file.rs:1851 — ""the id {key} names the worlds {other} and {}","; crates/mu-core/src/journal/file.rs:1873 — "return Err(RestoreError::EndsEarly(self.head.last_seq));"; crates/mu-cli/tests/journal_backup.rs:820 — "still_waits(&server).await;"; crates/mu-cli/tests/journal_backup.rs:847 — "fails_with(&output, "names the worlds alpha/aria and beta/bryn");"; crates/mu-cli/tests/journal_backup.rs:856 — "fails_with(&output, "the backup ends before event 5");"; crates/mu-core/src/journal/file.rs:3163 — "assert_eq!(error.to_string(), "the world alpha/aria has two ids");" |  | 3 |
| A restore reads a backup of the version 1 | MET | crates/mu-core/src/journal/migrate.rs:611 — "let old = link_v1(&self.old, event, origin);"; crates/mu-core/src/journal/file.rs:1669 — "Chain::V1 => Mode::V1(Rekey::new("; crates/mu-cli/tests/journal_backup.rs:700 — "assert_eq!(hello(&server).await.last_seq, 5);"; crates/mu-cli/tests/journal_backup.rs:724 — "assert_eq!(alpha[0], alpha[1]);"; crates/mu-cli/tests/journal_backup.rs:743 — "fails_with(&output, "line 4");" |  | 3 |
| A restart brings the worlds back | PARTIAL | crates/mu-server/src/serve.rs:191 — "let to_connect = portal.to_connect();"; crates/mu-server/src/control.rs:86 — "to_connect.map(\|soon\| (world.clone(), soon.contains(world)))"; crates/mu-server/src/host.rs:453 — "world.autoconnect = *up;"; crates/mu-server/src/store.rs:1613 — "let done = edit.apply(&portal, &recipe, &store).await;"; crates/mu-cli/tests/server_control.rs:850 — "game.accepts(before + 1).await;"; crates/mu-server/tests/host.rs:790 — "Ending::Restart(vec![("alpha/aria".parse().unwrap(), true)])" | All seven scenarios hold and have a test. One sentence says more than the code does: "A world that the server was about to connect by itself SHALL count as not disconnected." Input with the wrong result: one mu config reload adds alpha/aria with autoconnect and a slow password, and turns autoconnect on for the listed, disconnected world beta/bryn. During the read of alpha/aria the user runs mu server restart. The reload would connect beta/bryn next, but the record has it as down, so the new server keeps it disconnected. Not covered of design.md does not list this input. | 3 |
| A link to nothing under scripts counts by its name | MET | crates/mu-core/src/world/snapshot.rs:24 — "!name.starts_with('.') && name.to_ascii_lowercase().ends_with(".lua")"; crates/mu-core/src/world/snapshot.rs:263 — "if !Self::other_of_scripts(parts) {"; crates/mu-core/src/world/dir.rs:53 — "return Err(ConfigError::new(path, text.clone()));"; crates/mu-cli/tests/world_config.rs:1999 — "assert_eq!(stderr(&output), "", "{path}");"; crates/mu-cli/tests/world_config.rs:2000 — "assert_eq!(succeeds(&output), "alpha/aria\\n", "{path}");"; crates/mu-cli/tests/world_config.rs:2007 — "fails_naming(&list_with_a_link_to_nothing(path), &[path]);" |  | 3 |
| Each character file makes one world | MET | crates/mu-core/src/world/dir.rs:184 — "fn key_of(path: &str) -> Result<LayerKey, ConfigError> {"; crates/mu-core/src/world/snapshot.rs:264 — "self.keep(parts, SnapEntry::of_io(&error));"; crates/mu-core/src/world/snapshot.rs:352 — "matches!(parts, [first, .., name] if first == SCRIPTS_DIR && !is_lua_name(name))"; crates/mu-cli/tests/world_config.rs:248 — ""alpha/ann\\nalpha/aria\\nbeta/bryn\\n""; crates/mu-cli/tests/world_config.rs:257 — "&["characters/gamma/gil.toml", "games/gamma.toml"],"; crates/mu-cli/tests/world_config.rs:264 — "fails_naming(&config.list(), &["games/Beta.toml"]);"; crates/mu-cli/tests/world_config.rs:271 — "fails_naming(&config.list(), &[path]);"; crates/mu-cli/tests/world_config.rs:278 — "fails_naming(&config.list(), &["characters/alpha.toml"]);"; crates/mu-cli/tests/world_config.rs:284 — "fails_naming(&config.list(), &["games/old/alpha.toml"]);"; crates/mu-cli/tests/world_config.rs:290 — "fails_naming(&config.list(), &["characters/alpha/aria/x.toml"]);"; crates/mu-cli/tests/world_config.rs:432 — "fails_naming(&config.list(), &["games/beta"]);" |  | 3 |
| A failed step undoes the steps before it | MET | crates/mu-server/src/store/rename.rs:568 — "for step in undo.into_iter().rev() {"; crates/mu-server/src/store/rename.rs:302 — "{old}: the rename failed at the step that {}: {reason}"; crates/mu-server/src/store/rename.rs:572 — "the world {} out of the server until the next mu config reload: {reason}"; crates/mu-server/src/store/rename.rs:251 — "applied.remove(&old);"; crates/mu-cli/tests/world_rename.rs:1322 — "exits_naming(&output, 1, &["clients/global.toml"]);"; crates/mu-cli/tests/world_rename.rs:1363 — "&["clients/global.toml", "op://MUSH/new456/password"],"; crates/mu-server/tests/store.rs:2062 — "assert_eq!(tree(dir.path()), before);"; crates/mu-server/tests/store.rs:2199 — "the undo left the world alpha/aria out of the server until the next mu config"; crates/mu-server/tests/store.rs:2204 — "assert!(portal.state(&old).is_err());"; crates/mu-server/tests/store.rs:2208 — "assert_eq!(portal.ids().get(&old), Some(id));"; crates/mu-server/tests/store.rs:2684 — "assert_eq!(listed, std::slice::from_ref(&aria));" |  | 3 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| An older server that sends neither table | crates/mu-cli/src/config_verb.rs: tables_that_an_older_server_does_not_send_have_their_defaults | covered | pass | 3 |
| The journal goes on after a restore | crates/mu-cli/tests/journal_backup.rs: the_journal_goes_on_after_a_restore | covered | pass | 3 |
| A restored world keeps its id | crates/mu-cli/tests/journal_backup.rs: a_restored_world_keeps_its_key | covered | pass | 3 |
| A changed text | crates/mu-cli/tests/journal_backup.rs: a_changed_text_names_its_line | covered | pass | 3 |
| A backup that ends early | crates/mu-cli/tests/journal_backup.rs: a_backup_that_ends_early_fails | covered | pass | 3 |
| A later version | crates/mu-cli/tests/journal_backup.rs: a_later_version_names_line_1 | covered | pass | 3 |
| A line that is not JSON | crates/mu-cli/tests/journal_backup.rs: a_line_that_is_not_json_names_its_line | covered | pass | 3 |
| A version 2 line with no world id | crates/mu-cli/tests/journal_backup.rs: a_version_2_line_without_a_world_key_is_refused | covered | pass | 3 |
| A version 1 line with a world id | crates/mu-cli/tests/journal_backup.rs: a_version_1_line_with_a_world_key_is_refused | covered | pass | 3 |
| A world id with two names | crates/mu-cli/tests/journal_backup.rs: an_id_with_two_world_names_is_refused | covered | pass | 3 |
| A restore of a version 1 backup | crates/mu-cli/tests/journal_backup.rs: a_restore_of_a_version_1_backup | covered | pass | 3 |
| A backup of the restored journal has the version 2 | crates/mu-cli/tests/journal_backup.rs: a_backup_of_the_restored_journal_has_the_version_2 | covered | pass | 3 |
| A changed text in a version 1 backup | crates/mu-cli/tests/journal_backup.rs: a_changed_text_in_a_version_1_backup | covered | pass | 3 |
| A world connected by hand comes back | crates/mu-cli/tests/server_control.rs: hand_connected_world_comes_back | covered | pass | 3 |
| A world that waits comes back | crates/mu-cli/tests/server_control.rs: waiting_world_comes_back | covered | pass | 3 |
| A world disconnected by hand stays down | crates/mu-cli/tests/server_control.rs: disconnected_world_stays_down | covered | pass | 3 |
| A new world follows autoconnect | crates/mu-cli/tests/server_control.rs: new_world_follows_autoconnect | covered | pass | 3 |
| A bad record | crates/mu-cli/tests/server_control.rs: bad_restart_record_warns | covered | pass | 3 |
| A removed world | crates/mu-cli/tests/server_control.rs: removed_world_is_ignored | covered | pass | 3 |
| A restart while the server reads the password of a world | crates/mu-cli/tests/server_control.rs: a_restart_during_a_password_read_connects_the_world | covered | pass | 3 |
| A link to nothing in the place of a layer directory | crates/mu-cli/tests/world_config.rs: a_link_to_nothing_with_no_lua_name_is_ignored | covered | pass | 3 |
| The lock file of an editor | crates/mu-cli/tests/world_config.rs: a_link_to_nothing_with_no_lua_name_is_ignored | covered | pass | 3 |
| A link to nothing with the name of a Lua file | crates/mu-cli/tests/world_config.rs: a_link_to_nothing_with_a_lua_name_is_an_error | covered | pass | 3 |
| Worlds from character files | crates/mu-cli/tests/world_config.rs: worlds_from_character_files | covered | pass | 3 |
| A character with no game | crates/mu-cli/tests/world_config.rs: character_with_no_game | covered | pass | 3 |
| A file name outside the id rule | crates/mu-cli/tests/world_config.rs: file_name_outside_the_id_rule | covered | pass | 3 |
| A stray file | crates/mu-cli/tests/world_config.rs: stray_file | covered | pass | 3 |
| A stray character file | crates/mu-cli/tests/world_config.rs: a_stray_character_file | covered | pass | 3 |
| A stray game file | crates/mu-cli/tests/world_config.rs: a_stray_game_file | covered | pass | 3 |
| A stray file under a character | crates/mu-cli/tests/world_config.rs: a_stray_file_under_a_character | covered | pass | 3 |
| A link to nothing | crates/mu-cli/tests/world_config.rs: link_to_nothing_is_an_error | covered | pass | 3 |
| A layer file that the server cannot write | crates/mu-cli/tests/world_rename.rs: a_failed_layer_write_undoes_the_rename | covered | pass | 3 |
| A journal that refuses the rename | crates/mu-server/tests/store.rs: a_journal_that_refuses_the_rename_undoes_the_files | covered | pass | 3 |
| An undo that fails | crates/mu-cli/tests/world_rename.rs: an_undo_that_fails_names_the_leftovers | covered | pass | 3 |
| An undo that cannot add the world again | crates/mu-server/tests/store.rs: an_undo_that_cannot_add_the_world_again | covered | pass | 3 |
| A reload adds the world that a failed undo left out | crates/mu-server/tests/store.rs: an_undo_that_cannot_add_the_world_again | covered | pass | 3 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_link_to_nothing_with_no_lua_name_is_ignored)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=a_link_to_nothing_with_a_lua_name_is_an_error)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_config --locked -E 'test(=worlds_from_character_files) | test(=character_with_no_game) | test(=file_name_outside_the_id_rule) | test(=stray_file) | test(=a_stray_character_file) | test(=a_stray_game_file) | test(=a_stray_file_under_a_character) | test(=link_to_nothing_is_an_error)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --lib --locked -E 'test(=config_verb::tests::tables_that_an_older_server_does_not_send_have_their_defaults) | test(=config_verb::tests::a_table_that_the_server_sends_keeps_its_values)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=the_journal_goes_on_after_a_restore) | test(=a_restored_world_keeps_its_key)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_changed_text_names_its_line) | test(=a_backup_that_ends_early_fails) | test(=a_later_version_names_line_1) | test(=a_line_that_is_not_json_names_its_line) | test(=a_version_2_line_without_a_world_key_is_refused) | test(=a_version_1_line_with_a_world_key_is_refused) | test(=an_id_with_two_world_names_is_refused)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_restore_of_a_version_1_backup) | test(=a_backup_of_the_restored_journal_has_the_version_2) | test(=a_changed_text_in_a_version_1_backup)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --test store --locked -E 'test(=a_journal_that_refuses_the_rename_undoes_the_files) | test(=an_undo_that_cannot_add_the_world_again)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=a_failed_layer_write_undoes_the_rename) | test(=an_undo_that_fails_names_the_leftovers)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test server_control --locked -E 'test(=a_restart_during_a_password_read_connects_the_world)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --test host --locked -E 'test(=a_restart_during_the_password_read_of_the_start_records_the_world_up)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test server_control --locked -E 'test(=hand_connected_world_comes_back) | test(=waiting_world_comes_back) | test(=disconnected_world_stays_down) | test(=new_world_follows_autoconnect) | test(=bad_restart_record_warns) | test(=removed_world_is_ignored)'` (round 3)
- exit 0: `openspec validate change-spec-config-journal --strict` (round 3)
- exit 0: `mise run check` (round 3)

## Dropped

None.

## Lens notes

- verify: The read check of task 1.4 holds: the RENAMED section of specs/world-config/spec.md gives the requirement the name 'The tables of a layer'.
- verify: The test of the scenario calls render and not the verb over a socket. The verb prints render(&reply), and the_defaults_of_seen in crates/mu-cli/tests/config_store.rs runs the verb against a current server.
- verify: unlisted-edge: a version 1 line with the field world_key set to null reads as a line with no world_key, so the restore takes it, although the schema of the version 1 allows no such field. No scenario names a null value.
- verify: The diff of crates/mu-cli/tests/journal_backup.rs changes two comments only, so this batch has no new test or wait to judge.
- verify: Decision D2 holds: the two removed requirements come back under the new names with each of their scenarios. Decisions D3, D4 and D5 concern requirements of other batches.
- verify: unlisted-edge: a restart while the server reads the password for a connect that the user asked for. The world is disconnected and the server does not connect it by itself, so the record has it as down and the new server does not connect it.
- verify: a_restart_during_a_password_read_connects_the_world reads the count of the game after the second password read. If the old server connected and the test had not yet accepted that connection, the last wait could end on it. The second read already proves that the new server starts a connect, and no order of events fails the test with correct code.
- verify: waiting_world_comes_back, which this change does not touch, reads the state one time after the restart. The new server connects its worlds in a task beside the API, so the test relies on that task being faster than the exit of the verb.
- verify: Decision D4 holds in the code of the new test, and I5 is enforced and tested at the paths that design.md names. The tests of I1 to I4 exist. The other batches judge the requirements behind them.
- verify: The runs of the tasks 2.7, 2.8 and 2.9, which cover this requirement, each ended with exit status 0.
- verify: This batch checked D1 and D3 for the links and invariant I2. The code and the test that I2 names are at the paths that design.md gives. D2, D4, D5 and the other invariants belong to the requirements of the other batches.
- verify: The words 'any other file that ends in .toml' do not except a file such as scripts/global/notes.toml, which the server ignores. The standing requirement 'A script is a file in the directory of its layer' states that rule, and this change does not alter those words.
- verify: The end of an_undo_that_cannot_add_the_world_again (crates/mu-server/tests/store.rs:2208) reads the id registry and not the list of worlds. WorldEdit::Add makes the id cell before portal.add, so this line alone does not prove the list. a_journal_that_works_again proves that half. An assertion on portal.listed() would prove both in one place.
- verify: Invariant I4 holds: crates/mu-server/src/store/rename.rs writes the text, and its test exists and asserts it.
- verify: This batch judged only its own requirement and I4. It leaves the tests that the diff adds, which belong to other requirements, to the batches of those requirements.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"`world-config`: the requirement \\"The tables and arrays of a layer\\" gets the name \\"The tables of a layer\\", because a layer has no array at its top level (#470)."] | resolved | resolved in round 3 from fixed 1f6b18a35a3b8ae0b16d2ab0714739752e8cf501 | 1 |  | severity? should-fix 0.75 | No ADDED or MODIFIED requirement and no read check of a task carries the new name of the layer requirement. The RENAMED section of the delta does make the rename, so the gap is the missing check in tasks.md and not the rename itself. |
| R-2 | 1 | 3 | should-fix | in-change | next-change | ["artifact",["design.md","Not covered"],"it is an entry that cannot be read, and the requirement \\"Each character file makes one world\\" makes it an error."] | resolved | resolved in round 3 from fixed 1f6b18a35a3b8ae0b16d2ab0714739752e8cf501 | 1 |  | severity? blocker 0.69 | The design cites the requirement "Each character file makes one world" for the path scripts alone, but that requirement makes every link to nothing an error. The new requirement ignores most links under scripts, so after the archive the spec holds two rules that contradict each other. |
| R-3 | 1 | 3 | should-fix | deviates-design | false-test | ["artifact",["design.md","D4: Two tests decide the restart scenario"],"A test of the whole scenario with a slow store needs a store that the binary does not have."] | resolved | resolved in round 3 from fixed 1f6b18a35a3b8ae0b16d2ab0714739752e8cf501 | 1 |  | scope? in-change 0.67 | D4 rejects a test of the whole restart scenario because the binary has no slow store. The binary reads op:// through a program that server.toml names, and a test of the binary already holds the password read of an autoconnect world open with the fake op. |
| R-4 | 1 | 3 | should-fix | in-change | next-change | ["artifact",["specs/world-config/spec.md","Requirement: A link to nothing under scripts counts by its name"],"THEN the server SHALL ignore the link, also in the place of the directory of a layer"] | resolved | resolved in round 3 from fixed 1f6b18a35a3b8ae0b16d2ab0714739752e8cf501 | 1 |  |  | The standing rule that every entry that cannot be read, such as a link to nothing, is an error has no exception for scripts, so after the archive two requirements of world-config give opposite results for scripts/global/.#a.lua. |
| R-5 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["tasks.md","2. The scenarios with a test"],"-E 'test(=a_restored_world_keeps_its_key)'`. Covers: A restored journal has the identity of its backup"] | resolved | resolved in round 3 from fixed 1f6b18a35a3b8ae0b16d2ab0714739752e8cf501 | 1 |  |  | Task 2.2 covers "A restored journal has the identity of its backup" but its command runs only the test of the world id, so the check passes with the scenario "The journal goes on after a restore" broken. |
| R-6 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["tasks.md","2. The scenarios with a test"],"the scenarios \\"A version 2 line with no world id\\", \\"A version 1 line with a world id\\" and \\"A world id with two names\\" pass"] | resolved | resolved in round 3 from fixed 1f6b18a35a3b8ae0b16d2ab0714739752e8cf501 | 1 |  |  | Task 2.3 covers "A restore refuses a backup that fails its check" but names tests for three of its seven scenarios. A changed text, A backup that ends early, A later version and A line that is not JSON have no named test. |
| R-7 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["tasks.md","2. The scenarios with a test"],"-E 'test(=an_undo_that_cannot_add_the_world_again)'`. Covers: A failed step undoes the steps before it"] | resolved | resolved in round 3 from fixed 1f6b18a35a3b8ae0b16d2ab0714739752e8cf501 | 1 |  |  | Task 2.5 covers "A failed step undoes the steps before it" but names a test for its two new scenarios only. The scenarios of the layer file, of the journal that refuses and of the undo that fails have no named test. |
| R-8 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["tasks.md","2. The scenarios with a test"],"-E 'test(=hand_connected_world_comes_back)'`. Covers: A restart brings the worlds back"] | resolved | resolved in round 3 from fixed 1f6b18a35a3b8ae0b16d2ab0714739752e8cf501 | 1 |  |  | Tasks 2.6 and 2.7 cover "A restart brings the worlds back" but no command runs a test of five of its scenarios: a world that waits, a world disconnected by hand, a new world, a bad record and a removed world. |
| R-9 | 1 | 1 | should-fix | in-change | drift | ["artifact",["specs/world-config/spec.md","Requirement: A link to nothing under scripts counts by its name"],"IF the name of a link to nothing under `scripts` starts with `.`, or does not end in `.lua` in any case, THEN the server SHALL ignore the link"] | accepted | ticket: none; reason: The owner wants a requirement that a reader understands with no other requirement, so the new requirement states the name rule itself. |  |  |  | The new link requirement of world-config states again the name rule by which the requirement 'A script is a file in the directory of its layer' ignores an entry under scripts. |
| R-10 | 1 | 3 | suggestion | in-change |  | ["artifact",["specs/config-store/spec.md","Requirement: mu config show prints the defaults of a table that the server does not send"],"its reply holds no table `seen` or no table `time-dividers`"] | resolved | resolved in round 3 from fixed 1f6b18a35a3b8ae0b16d2ab0714739752e8cf501 | 1 |  | severity? should-fix 0.66 | The requirement holds for a reply that lacks only one of the two tables, but the scenario and the test use a reply that lacks both. No artifact lists a reply with one table. |
| R-11 | 1 | 3 | suggestion | in-change |  | ["artifact",["specs/world-config/spec.md","Requirement: A link to nothing under scripts counts by its name"],"A link to nothing is a symbolic link to a path that does not exist."] | resolved | resolved in round 3 from fixed 1f6b18a35a3b8ae0b16d2ab0714739752e8cf501 | 1 |  | scope? beyond-scope 0.70 | Under scripts, mu also ignores a link that it cannot follow for another reason than a missing path. A link at scripts/games/alpha to a directory that the user cannot read drops the scripts of the game with no message, and no artifact lists it. |
| R-12 | 1 | 3 | suggestion | in-change |  | ["artifact",["specs/server-process/spec.md","Requirement: A restart brings the worlds back"],"A world that the server was about to connect by itself SHALL count as not disconnected."] | resolved | resolved in round 3 from fixed 1f6b18a35a3b8ae0b16d2ab0714739752e8cf501 | 1 |  |  | A world that the server is about to connect counts as not disconnected here, and the force rule of the same spec refuses a stop or a restart for a world that is not disconnected. mu does not count such a world for the force rule, and no artifact says so for mu server stop. |
| R-13 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/server-process/spec.md","Requirement: A restart brings the worlds back"],"A world that the server was about to connect by itself SHALL count as not disconnected."] | fixed | 27216b72c1f8e894c0df4079f75861a6e6cef44d | 3 |  | scope? beyond-scope 0.61; severity? should-fix 0.61 | A reload applies its world edits one after the other, and a world enters the to_connect set only when its own connect starts. A listed, disconnected world whose autoconnect the reload turns on, and whose edit waits behind the slow password read of an earlier world, is not in the set. A restart then records it as down, so the new server keeps it down. The new sentence says that a world that the server was about to connect by itself counts as not disconnected. |
| R-14 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A restart brings the worlds back"] | fixed | 27216b72c1f8e894c0df4079f75861a6e6cef44d | 3 |  |  | the requirement 'A restart brings the worlds back' is PARTIAL: All seven scenarios hold and have a test. One sentence says more than the code does: "A world that the server was about to connect by itself SHALL count as not disconnected." Input with the wrong result: one mu config reload adds alpha/aria with autoconnect and a slow password, and turns autoconnect on for the listed, disconnected world beta/bryn. During the read of alpha/aria the user runs mu server restart. The reload would connect beta/bryn next, but the record has it as down, so the new server keeps it disconnected. Not covered of design.md does not list this input. |

## Reviewed files

| path | content | patch |
|---|---|---|
| crates/mu-cli/src/config_verb.rs | 5049e8b629bd2f160b24b54b3fb04463680aa7a3 | sha256:f95edb2d65e8a69036a99ef6944aa0ad4c00bcafeb36e1f677d97da5492d8c90 |
| crates/mu-cli/tests/journal_backup.rs | 35dff1815b292aa12dbb6671a1461a69a72243c8 | sha256:5318b7d13fd15ce0684c81bb38d75699f49ecbb984b7bdef525ed4d726937f44 |
| crates/mu-cli/tests/server_control.rs | 45efba0b61a8e84ea1b3e293a761ec55bc0603f2 | sha256:ab5e8031d10cc0293fdfd806887a276995afceefbac156ca8af17ec776ee1f67 |
| crates/mu-cli/tests/world_config.rs | 06933c644876a6de4ec059713814f33785a3364c | sha256:2a7c6092d5d2b3919e6fffadf08df05abf7a925105197e40d2d64f0512f1c8d3 |
| openspec/changes/change-spec-config-journal/.openspec.yaml | 1ccef7431f2c4b0468bd9759a8eb1b46b3b6d120 |  |
| openspec/changes/change-spec-config-journal/clarify.md | 87ebc85ebe718456dde0621e00bed7bc007e8e9e |  |
| openspec/changes/change-spec-config-journal/design.md | 906cb3ee030b1eecd2c05971e359f5dbcbeec8f5 |  |
| openspec/changes/change-spec-config-journal/explore.md | 01d32034bbf362ef821c61ede874b8c2ef4c2124 |  |
| openspec/changes/change-spec-config-journal/proposal.md | f491f2e321eeb3b9e3d58bb801bed7e359a9ef81 |  |
| openspec/changes/change-spec-config-journal/specs/config-store/spec.md | a4c13688a2900588521c9d5b48b842fb882f05af |  |
| openspec/changes/change-spec-config-journal/specs/journal-backup/spec.md | 7591ffd62f8d367c6ab2642f5595d88f68d9fdb8 |  |
| openspec/changes/change-spec-config-journal/specs/server-process/spec.md | b312017cbe82be185eef7d77053e7aa3148ce507 |  |
| openspec/changes/change-spec-config-journal/specs/world-config/spec.md | 30645955a3d5114d8ba06849bf150de3cc25cdcd |  |
| openspec/changes/change-spec-config-journal/specs/world-rename/spec.md | 241544871cadd3704e35bcb6645be29b11063a75 |  |
| openspec/changes/change-spec-config-journal/tasks.md | sha256:06b21d208bbdf513ee2018d7481a9353a0ea8d7752dde184e6261467fb5f54a5 |  |
| openspec/review.json | absent |  |

## Plan review (2026-12-30)

Verdict approve at head 3d208c033f3bb7a258eebdb7e3f7d1bfc3c4ebc1.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
