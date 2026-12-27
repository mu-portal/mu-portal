---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-27T17:05:00+00:00
head: fdd6f66486fac4a0eac9943d52b209e1db0b9f21
round: 3
next_id: 32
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
| R-19 | verify | blocker | in-change | The modified requirement asks for one client span for each call of the API, but PortalClient::report_presence calls ReportPresence with no call_span and no ended. So the call has no span of the kind client, and a refusal of it marks none. The code is older than this change, and D13 of the archived change presence chose it, but the delta states the sentence again with no exception. | crates/mu-client/src/presence.rs:170 — "let end = self.services.play.report_presence(reports).await;" | State the exception in the delta of client-connection: the call ReportPresence, which stays open while the client runs, gets no span of the client. If the owner wants the span instead, wrap the call in call_span and ended with no world, because the telemetry holds no current world, and add a test. |  | severity? should-fix 0.74 | unmet-requirement |
| R-20 | verify | blocker | in-change | The test of the scenario 'A current world that another journal does not hold' passes when the drop at the load is removed. It reads the record only through WatchPresence, and Inner::seen gives no world for an id that the journal does not hold. So a record that keeps the old id in memory and in the file gives the same answer. | crates/mu-server/tests/presence.rs:957 — "async fn a_current_world_that_another_journal_does_not_hold() {" | Read the stored value too: stop the second server before the new report, and assert with rows(&home) that the record of desk has current_world_id None and the same last_used_ms. Then start again and send the report. |  |  | false-test |
| R-21 | verify | blocker | in-change | The test of the scenario 'A current world after a restore' passes when Inner::follow does not clear the current world of a record. After the restore the journal does not hold the old id, so the filter named() of the answer gives an empty current world for a record that still has the old id. | crates/mu-server/tests/presence.rs:1169 — "async fn a_current_world_after_a_restore() {" | Assert the stored value: in this test or in one beside it, stop the server after the restore and before another report, and assert with rows(&home) that the record of desk has current_world_id None. A unit test that reads the record of Inner after Presence::follow does the same. |  |  | false-test |
| R-22 | verify | blocker | in-change | The test of the scenario 'Two clients of a device after a restore' passes when follow does not clear the current world of an attached client, which is the code it is for. When the first client leaves, settle then puts the old id back into the record, and the filter named() of the answer hides it. | crates/mu-server/tests/presence.rs:1200 — "async fn two_clients_of_a_device_after_a_restore() {" | After the first client leaves, stop the server and assert with rows(&home) that the record of desk has current_world_id None. Without line 651 the file then holds the old id, so the test fails. |  |  | false-test |
| R-23 | verify | blocker | in-change | A restore counts a change of the list only if the id of a loaded world changed. With no loaded world, or with loaded worlds that already have the ids of the backup, the count stays and no stream of WatchConfig gets a message. The requirement and D6 state the count for each restore, with no condition. | crates/mu-core/src/portal.rs:514 — "if !changed.is_empty() {" | Call self.router.changed() in Portal::refresh_ids for each call, with no test of the changed names, and correct its doc comment. Add a test that restores into a server with no loaded world and reads a new count from WatchConfig. If the condition is intended, state it in the requirement and in D6 instead. |  | severity? should-fix 0.63 | unmet-requirement |
| R-24 | verify | blocker | in-change | The WorldChange of a removed world names the world and gives an empty world_id. The session takes the cell out of the registry before it answers the retire, and world_change reads the registry only after that. This holds for the answer of RemoveWorld and for a removed world in the answer of ReloadConfig. The requirement states no exception, and design.md records none. | crates/mu-server/src/service.rs:636 — "world_id: convert::world_id(ids.get(world))," | Read the id with WorldIds::get before the edit takes the world out, carry it in EditDone and Reloaded, and give it to world_change. Correct the comment of WorldChange.world_id in portal.proto. Add a test that removes a world and compares the world_id of the change with the id of ListWorlds before the remove. If the empty field is wanted, state the exception in the requirement instead. |  |  | unmet-requirement |
| R-25 | verify | blocker | deviates-design | An Event of a world that the server does not list names the world and gives an empty world_id, in Subscribe and in SearchLines. The journal keeps the events and the id of a removed world, but both handlers read the id only from the registry of the listed worlds. The requirement states no exception, and design.md records none. | crates/mu-server/src/service.rs:303 — "let id = ids.get(&event.world);"; scope basis: design.md > D3: One registry keeps the id of each listed world — "so no handler takes the lock of the journal for an id." | For a world with no cell, take the id from Journal::worlds, for example one time for each stream or search page and again for an unknown name. Record the change in D3, and correct the comment of Event.world_id in portal.proto. Add a test that removes a world with one event and reads the event with its id. If the empty field is wanted, state the exception in the requirement instead. |  | severity? should-fix 0.60 | unmet-requirement |
| R-26 | verify | blocker | in-change | A script that runs `table.freeze(mu.world)` keeps the id from before a restore for the life of its Lua state. `raw_set` of mlua refuses a read-only table, `write_id` drops that error, and it then stores the new id as written, so no later line tries again and nothing is logged. The comment beside it says that only a lack of memory can fail the set. The same skip of a retry follows a set that fails for memory. | crates/mu-core/src/lua.rs:550 — "let _ = table.raw_set("id", id.to_string());" | In `write_id`, clear the read-only flag of the table with `set_readonly(false)`, set the key, and put the flag back. Store the new id in `world_tables.id` only when each set worked. Correct the comment. Add a test beside `the_key_id_follows_the_cell` whose script freezes `mu.world` at its load. |  |  | unmet-requirement |
| R-27 | verify | blocker | in-change | the requirement 'The client library makes a span for each call' is PARTIAL: The sentence is: 'mu-client SHALL make one span of the kind client for each call of the API'. The call ReportPresence of PortalClient::report_presence makes no span. All five scenarios hold with tests that passed, and the rename to mu.world.name is complete in mu-client. The gap is older than this change: the archived change presence decided it in its D13, and no spec states the exception. One sentence in the delta closes it. | review > requirement — "The client library makes a span for each call" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-28 | verify | blocker | in-change | the requirement 'A value with an id that the journal does not hold goes' is PARTIAL: The code holds: Inner::follow drops the values, and an answer filters each unknown id. But no test fails when the drop of the current world is removed, for a record or for an attached client. The tests of three of the four scenarios read only the answer of WatchPresence, where the filter named() hides an id that stayed. See ver-1, ver-2 and ver-3. An assertion on the rows of the presence file closes the gap. | review > requirement — "A value with an id that the journal does not hold goes" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-29 | verify | blocker | in-change | the requirement 'A restore gives each world the id of the backup' is PARTIAL: The ids hold, and both scenarios have a test that fails without its behavior. The code breaks this part of the sentence: "The server SHALL then count one change of the list of the worlds in each stream of `WatchConfig`". Input: a server with --wait-for-restore and no loaded world, with an open WatchConfig stream, restores a backup with events. Portal::refresh_ids finds no changed id and skips the count, so the stream gets no message. The same holds if each loaded world already has the id of the backup. | review > requirement — "A restore gives each world the id of the backup" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-30 | verify | blocker | in-change | the requirement 'The API gives the id of a world beside its name' is PARTIAL: The five scenarios hold and have tests. The code breaks the sentence "Seven messages of the API SHALL hold the id of the world that they name, beside its name." Input 1: RemoveWorld for the disconnected world alpha/bryn answers a WorldChange with world alpha/bryn and an empty world_id (ver-1). Input 2: after that remove, Subscribe from 1 gives the old events of alpha/bryn with an empty world_id (ver-2). The section Not covered of design.md lists neither input. Fix the code, or state the exception for a world that the server does not list in the requirement. | review > requirement — "The API gives the id of a world beside its name" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-31 | verify | blocker | in-change | the requirement 'The key id of mu.world holds the id of the world' is PARTIAL: All three scenarios hold and have a test that fails without the behavior. The sentence "WHEN a restore gives the world another id, the script SHALL read the new id from its next line on." fails for one input: a script that runs `table.freeze(mu.world)` at its load. The write of the new id into the read-only table fails, `write_id` drops the error and marks the id as written, so the script reads the old id until its scripts load again. ver-1 names the lines. | review > requirement — "The key id of mu.world holds the id of the world" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 055a18fb41b9d3ca85fd8e153688838a9fcba406 | e0f8b961852eb25b3fc36fb4e48a9a1319fd6aee53c6848c118a3340c179ec53 | 4a9f4389e3d3 | changes-requested | 18 | 0 | 0 | 0 |  |
| 2 | plan | check | dd3c81c843b5f7af4bb5096739bb1cd33a7e3924 | 878e4f7eb0ed65ea399bb4de687594262ac650c33154a36af33159078db2c84f | 69cce5613983 | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | fdd6f66486fac4a0eac9943d52b209e1db0b9f21 | 5e61677fdbbb867e09a7a7943984c37c893ff9bf9fc267b307503a9c5ff9533a | 69cce5613983 | changes-requested | 13 | 0 | 0 | 18 |  |

## Judge

judge: 16 questions, 0.001 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| The client library makes a span for each call | PARTIAL | crates/mu-client/src/telemetry.rs:25 — "span.record("mu.world.name", world);"; crates/mu-client/src/client.rs:142 — "let span = call_span(spec, world);"; crates/mu-client/src/presence.rs:170 — "let end = self.services.play.report_presence(reports).await;"; crates/mu-cli/tests/client_library.rs:250 — "let fields = ["mu.world.name", "rpc.system", "rpc.service", "rpc.method"]"; crates/mu-cli/tests/client_library.rs:274 — "assert_eq!(failure_of(&span), (true, Some("not_found".to_owned())));" | The sentence is: 'mu-client SHALL make one span of the kind client for each call of the API'. The call ReportPresence of PortalClient::report_presence makes no span. All five scenarios hold with tests that passed, and the rename to mu.world.name is complete in mu-client. The gap is older than this change: the archived change presence decided it in its D13, and no spec states the exception. One sentence in the delta closes it. | 3 |
| A snapshot gives the id of each world | MET | crates/mu-model/src/state/session.rs:188 — "self.id = Some(listed.id).filter(\|id\| !id.is_empty());"; crates/mu-model/src/server.rs:451 — "self.session.at_mut(index).learn(listed);"; crates/mu-model/src/state.rs:424 — "id: world.id().map(str::to_owned),"; crates/mu-model/tests/snapshot.rs:78 — "Some("01JG3ZK0A1B2C3D4E5F6G7H8J9")"; crates/mu-model/tests/snapshot.rs:90 — "(Some("01JG3ZK0A1B2C3D4E5F6G7H8JA"), Some(ARIA))"; crates/mu-model/tests/snapshot.rs:98 — "assert_eq!(id_of_aria(&rig), None);" |  | 3 |
| The presence file names a world by its id | MET | crates/mu-server/src/presence/store.rs:292 — ""INSERT OR REPLACE INTO records (kind, key, last_used_ms, current_world_id)"; crates/mu-server/src/presence/store.rs:307 — "let (world, stream) = (world.to_string(), stream.as_str());"; crates/mu-server/tests/presence.rs:713 — "assert_eq!(worlds, [&Some(id.clone())]);"; crates/mu-server/tests/presence.rs:716 — "assert_eq!(worlds, [&id, &id]);"; crates/mu-server/tests/presence.rs:723 — "assert_eq!(names, [""; 0]);" |  | 3 |
| The server moves a presence file of the format 1 | MET | crates/mu-server/src/presence/store.rs:72 — ""UPDATE records SET current_world_id = ?1 WHERE current_world = ?2","; crates/mu-server/src/presence/store.rs:163 — "let migrations = [M::up(FORMAT_1), M::up_with_hook(FORMAT_2, to_ids)];"; crates/mu-server/src/host.rs:463 — ".map(\|world\| Ok((id_of(&world.name)?, world)))"; crates/mu-server/tests/presence.rs:736 — "(Some(ARIA), DESK_USED_MS)"; crates/mu-server/tests/presence.rs:756 — "(Some(ARIA), &id)"; crates/mu-server/tests/presence.rs:779 — "(None, 1_798_034_000_000)"; crates/mu-server/tests/presence.rs:823 — "assert_eq!(state.positions(), ["alpha/bryn main 5"]);" |  | 3 |
| The server copies a presence file before it moves it | MET | crates/mu-identity/src/private_file.rs:297 — "keep_copy(&conn, path, kind, format)?;"; crates/mu-identity/src/private_file.rs:373 — "conn.execute("VACUUM INTO ?1", [target])"; crates/mu-server/tests/presence.rs:844 — "assert_eq!(hosts_of_format_1(&copy), ["attic", "desk"]);"; crates/mu-server/tests/presence.rs:863 — "assert_eq!(fs::read(copy_of(&home)).unwrap(), before);"; crates/mu-server/tests/presence.rs:877 — "matches!(warnings[..], [warning] if warning.contains(&copy)),"; crates/mu-server/tests/presence.rs:899 — "assert_eq!(names, ["journal.db.presence"]);" |  | 3 |
| A value with an id that the journal does not hold goes | PARTIAL | crates/mu-server/src/presence.rs:651 — "client.current_world = client.current_world.filter(\|world\| is_held(*world));"; crates/mu-server/src/presence.rs:656 — "record.current_world = None;"; crates/mu-server/src/presence.rs:704 — "current_world: record.current_world.and_then(\|id\| named(held, id)),"; crates/mu-server/tests/presence.rs:985 — "async fn a_rename_that_takes_the_name_of_a_removed_world() {" | The code holds: Inner::follow drops the values, and an answer filters each unknown id. But no test fails when the drop of the current world is removed, for a record or for an attached client. The tests of three of the four scenarios read only the answer of WatchPresence, where the filter named() hides an id that stayed. See ver-1, ver-2 and ver-3. An assertion on the rows of the presence file closes the gap. | 3 |
| A renamed world keeps its positions | MET | crates/mu-server/src/presence.rs:344 — "pub(crate) fn rename(&self) {"; crates/mu-core/src/journal/file.rs:1464 — ""UPDATE worlds SET name = ?1 WHERE key = ?2","; crates/mu-server/tests/presence.rs:1293 — "assert_eq!(named(&message), [position(ANN, "main", 10)]);"; crates/mu-server/tests/presence.rs:1312 — "assert_eq!(worlds, [("attic", Some(ANN)), ("desk", Some(ANN))]);"; crates/mu-server/tests/presence.rs:1033 — "assert_eq!(rows(&home), before);" |  | 3 |
| Each world of the journal has an id | MET | crates/mu-core/src/journal/file.rs:1491 — ""INSERT INTO worlds (key, name) VALUES (?1, ?2)","; crates/mu-core/src/journal/file.rs:1349 — "let key = known.unwrap_or_else(Ulid::generate);"; crates/mu-server/src/host.rs:455 — "ids.cell(world).map_err(\|source\| ServeError::WorldId {"; crates/mu-core/src/journal/file.rs:2235 — "assert_eq!(key_of(&path, 1), id.to_bytes());"; crates/mu-cli/tests/journal.rs:995 — "assert_eq!((events, format), (0, 4));"; crates/mu-cli/tests/journal.rs:1229 — "assert_eq!(listed_id(&session.server).await, id);" |  | 3 |
| Each event of the file is chained by a hash | MET | crates/mu-core/src/journal/file.rs:274 — "hasher.update(key.to_bytes());"; crates/mu-core/src/journal/file.rs:40 — "pub const GENESIS_TAG: &[u8] = b"mu-journal-v2";"; crates/mu-cli/tests/journal.rs:927 — "assert_eq!(stored, computed, "event {count}");"; crates/mu-cli/tests/journal.rs:937 — "assert_eq!(checked_chain(&path), RECORDED);" |  | 3 |
| A journal in memory gives ids | MET | crates/mu-core/src/journal.rs:771 — "fn world_id(&self, world: &WorldName) -> Result<Ulid, JournalError> {"; crates/mu-cli/tests/worlds.rs:1040 — "assert!(is_id(&id), "{id:?}");"; crates/mu-cli/tests/worlds.rs:1041 — "assert_eq!(event.world_id, id);" |  | 3 |
| The server lists a world only with an id | MET | crates/mu-server/src/host.rs:455 — "ids.cell(world).map_err(\|source\| ServeError::WorldId {"; crates/mu-cli/src/server.rs:180 — "let failed = served.as_ref().err().map(\|error\| fail(error));"; crates/mu-server/src/store.rs:1236 — "not_added: true,"; crates/mu-server/src/store.rs:1590 — "applied.remove(&done.world);"; crates/mu-server/src/store/worlds.rs:467 — "applied.remove(name);"; crates/mu-core/src/portal.rs:250 — ""the world is not listed, because it has no id: {error}""; crates/mu-server/tests/host.rs:733 — "text.contains("alpha/aria") && text.contains("the disk is full"),"; crates/mu-server/tests/store.rs:2153 — "assert_eq!(added.change, None);"; crates/mu-server/tests/store.rs:2196 — "assert_eq!(portal.ids().get(&aria).unwrap().to_string().len(), 26);"; crates/mu-core/tests/portal.rs:1113 — "assert_eq!(errors.len(), 1, "{logs}");" |  | 3 |
| A restore gives each world the id of the backup | PARTIAL | crates/mu-core/src/world_ids.rs:104 — "cell.set(id);"; crates/mu-core/src/portal.rs:514 — "if !changed.is_empty() {"; crates/mu-cli/tests/journal_backup.rs:474 — "assert_eq!(after[WORLD], key);"; crates/mu-cli/tests/journal_backup.rs:477 — "assert_ne!(after[BRYN], before[BRYN]);"; crates/mu-cli/tests/journal_backup.rs:496 — "assert!(changes().await > start);" | The ids hold, and both scenarios have a test that fails without its behavior. The code breaks this part of the sentence: "The server SHALL then count one change of the list of the worlds in each stream of `WatchConfig`". Input: a server with --wait-for-restore and no loaded world, with an open WatchConfig stream, restores a backup with events. Portal::refresh_ids finds no changed id and skips the count, so the stream gets no message. The same holds if each loaded world already has the id of the backup. | 3 |
| A world has an id from the system | MET | crates/mu-core/src/journal/file.rs:1487 — "let id = Ulid::generate();"; crates/mu-server/src/host.rs:455 — "ids.cell(world).map_err(\|source\| ServeError::WorldId {"; crates/mu-core/src/journal/file.rs:1464 — ""UPDATE worlds SET name = ?1 WHERE key = ?2","; crates/mu-cli/tests/worlds.rs:948 — "assert!(is_id(&id), "{id:?}");"; crates/mu-cli/tests/worlds.rs:960 — "assert_ne!(aria, bryn);"; crates/mu-cli/tests/worlds.rs:974 — "assert_eq!(id_of(&second.client(), "alpha/aria").await, id);"; crates/mu-cli/tests/worlds.rs:992 — "assert_eq!(id_of(&client, "alpha/bryn").await, id);"; crates/mu-cli/tests/world_rename.rs:209 — "assert_eq!(id_of("alpha/ann").await, id);" |  | 3 |
| The API gives the id of a world beside its name | PARTIAL | crates/mu-server/src/service.rs:636 — "world_id: convert::world_id(ids.get(world)),"; crates/mu-server/src/service.rs:303 — "let id = ids.get(&event.world);"; crates/mu-core/src/registry.rs:91 — "self.ids.remove(world);"; crates/mu-cli/tests/worlds.rs:1010 — "assert_eq!((event.world.as_str(), &event.world_id), ("alpha/aria", &id));"; crates/mu-server/tests/presence.rs:923 — "assert_eq!(message.positions, [seen]);" | The five scenarios hold and have tests. The code breaks the sentence "Seven messages of the API SHALL hold the id of the world that they name, beside its name." Input 1: RemoveWorld for the disconnected world alpha/bryn answers a WorldChange with world alpha/bryn and an empty world_id (ver-1). Input 2: after that remove, Subscribe from 1 gives the old events of alpha/bryn with an empty world_id (ver-2). The section Not covered of design.md lists neither input. Fix the code, or state the exception for a world that the server does not list in the requirement. | 3 |
| mu world list prints the id on request | MET | crates/mu-cli/src/world.rs:169 — "worlds.sort_by(\|a, b\| a.name.cmp(&b.name));"; crates/mu-cli/src/world.rs:186 — ""state": state.name(),"; crates/mu-cli/src/world.rs:204 — "Err(error) => fail(&error),"; crates/mu-cli/tests/worlds.rs:1102 — "assert_eq!(entry.id, id_of(&client, &entry.name).await);"; crates/mu-cli/tests/worlds.rs:1118 — "assert_eq!(shown, [("alpha/aria", "connected")]);"; crates/mu-cli/tests/worlds.rs:1126 — "assert_eq!(stdout(&output), "");" |  | 3 |
| mu world list with no flag prints no id | MET | crates/mu-cli/src/world.rs:207 — "WorldCommand::List { config, .. } => match config.worlds("world") {"; crates/mu-cli/tests/worlds.rs:1142 — "assert_eq!(stdout(&output), "alpha/aria\\n");"; crates/mu-cli/tests/worlds.rs:1144 — "assert_eq!(call, Err(std::io::ErrorKind::WouldBlock));" |  | 3 |
| The key id of mu.world holds the id of the world | PARTIAL | crates/mu-core/src/lua.rs:481 — "self.write_id();"; crates/mu-core/src/lua.rs:550 — "let _ = table.raw_set("id", id.to_string());"; crates/mu-server/src/service.rs:2063 — "self.portal.refresh_ids().await;"; crates/mu-cli/src/world.rs:509 — "LuaHost::load(world, &mu_core::IdCell::fixed(mu_core::Ulid::nil()))"; crates/mu-cli/tests/journal_backup.rs:521 — "assert_eq!(support::lines_at(&game, 1).await, [key]);"; crates/mu-cli/tests/worlds.rs:1161 — "assert_eq!(lines, [id]);"; crates/mu-cli/tests/world_input.rs:226 — "assert_eq!(clean(&input(&config, &["x"])), NO_ID);" | All three scenarios hold and have a test that fails without the behavior. The sentence "WHEN a restore gives the world another id, the script SHALL read the new id from its next line on." fails for one input: a script that runs `table.freeze(mu.world)` at its load. The write of the new id into the read-only table fails, `write_id` drops the error and marks the id as written, so the script reads the old id until its scripts load again. ver-1 names the lines. | 3 |
| A script knows its world and the origin of a line | MET | crates/mu-core/src/lua.rs:922 — "world_table.set("id", world_tables.id.to_string())?;"; crates/mu-core/src/lua.rs:926 — "world_table.set("login", world.login.as_ref().map(crate::world::Login::name))?;"; crates/mu-core/src/lua.rs:174 — "Self::Input(line) => function.call::<Value>((text, line.origin.name())),"; crates/mu-cli/tests/world_input.rs:210 — "assert_eq!(text, "alpha/aria\|alpha\|aria\|pennmush,tinymux\|Aria\\n");"; crates/mu-cli/tests/world_input.rs:220 — "assert_eq!(text, format!("{}\|alpha/aria\\n", NO_ID.trim_end()));"; crates/mu-cli/tests/world_input.rs:232 — "assert_eq!(clean(&input(&config, &["x"])), "nil\\n");"; crates/mu-cli/tests/world_input.rs:244 — "assert_eq!(clean(&output), "character,game,id,login,name,types\\n");"; crates/mu-cli/tests/world_input.rs:251 — ""player\\n""; crates/mu-core/tests/scripts.rs:1192 — "assert_eq!(game.wait_for_lines(2).await[1], "script");" |  | 3 |
| The telemetry of the server names a world by its id too | MET | crates/mu-server/src/service.rs:988 — "span.record("mu.world.id", tracing::field::display(id));"; crates/mu-core/src/session.rs:1277 — "mu.world.id = %self.parts.id.get(),"; crates/mu-core/src/session.rs:1301 — "state_gauge(self.world(), self.gauge_id, state, 0);"; crates/mu-server/src/service.rs:2063 — "self.portal.refresh_ids().await;"; crates/mu-server/src/images.rs:512 — "mu.world.id = self.id.map(tracing::field::display),"; crates/mu-cli/tests/telemetry.rs:1080 — "assert_eq!(attribute(&span, "mu.world.id"), Some(id));"; crates/mu-cli/tests/telemetry.rs:1108 — "assert_eq!(attribute(&connection, "mu.world.id"), Some(id));"; crates/mu-cli/tests/telemetry.rs:1125 — "("mu.world.id", &id),"; crates/mu-cli/tests/telemetry.rs:1143 — "assert_eq!(attribute(&span, "mu.world.id"), None);"; crates/mu-cli/tests/telemetry_engine.rs:756 — "assert_eq!((disconnected(old), disconnected(new)), (Some(0), Some(1)));"; crates/mu-cli/tests/journal_backup.rs:474 — "assert_eq!(after[WORLD], key);" |  | 3 |
| A span for each API call | MET | crates/mu-server/src/service.rs:710 — "mu.world.name = tracing::field::Empty,"; crates/mu-server/src/service.rs:986 — "span.record("mu.world.name", tracing::field::display(world));"; crates/mu-cli/tests/telemetry.rs:979 — "attribute(&span, "mu.world.name").as_deref(),"; crates/mu-cli/tests/telemetry.rs:1034 — "subscribe.end_time_unix_nano <= send.start_time_unix_nano,"; crates/mu-cli/tests/telemetry.rs:1058 — "Some("not_found")" |  | 3 |
| A span for each command of a world | MET | crates/mu-core/src/session.rs:1276 — "mu.world.name = %self.parts.world,"; crates/mu-core/src/session.rs:1285 — "command.record("otel.status_code", "ERROR");"; crates/mu-cli/tests/telemetry.rs:1177 — "assert_eq!(command.parent_span_id, call.span_id);"; crates/mu-cli/tests/telemetry.rs:1191 — "Some("system")"; crates/mu-cli/tests/telemetry.rs:1237 — "assert!(is_error(&sends[0]), "{:?}", sends[0]);" |  | 3 |
| A span for each connection of a world | MET | crates/mu-core/src/session.rs:1665 — "mu.world.name = %self.parts.world,"; crates/mu-core/src/session.rs:281 — "span.record("mu.connection.end", cause.end());"; crates/mu-cli/tests/telemetry.rs:1206 — "Some("stopped")"; crates/mu-cli/tests/telemetry.rs:1260 — "Some("connect_failed")"; crates/mu-cli/tests/telemetry.rs:1281 — "Some("closed")"; crates/mu-cli/tests/telemetry_engine.rs:902 — "assert_eq!(end.as_deref(), Some("lost"));"; crates/mu-cli/tests/telemetry_engine.rs:991 — "assert_eq!(end.as_deref(), Some("journal"));" |  | 3 |
| Metrics of the journal | MET | crates/mu-core/src/session.rs:1036 — ""monotonic_counter.mu.journal.events" = 1_u64,"; crates/mu-server/src/service.rs:295 — ""histogram.mu.subscriber.lag" = lag,"; crates/mu-server/src/service.rs:310 — ""monotonic_counter.mu.subscriber.lagged" = 1_u64,"; crates/mu-cli/tests/telemetry.rs:1295 — "assert_eq!(inputs, Some(2.0));"; crates/mu-cli/tests/telemetry.rs:1309 — "assert!(count >= 3, "{count}");"; crates/mu-cli/tests/telemetry_engine.rs:429 — "assert_eq!(memory.value("mu.subscriber.lagged", &[]), Some(1));" |  | 3 |
| Metrics of the worlds | MET | crates/mu-core/src/session.rs:1239 — ""monotonic_counter.mu.commands.dropped" = 1_u64,"; crates/mu-core/src/session.rs:1055 — ""monotonic_counter.mu.script.errors" = 1_u64,"; crates/mu-core/src/session.rs:1839 — ""monotonic_counter.mu.keepalive.sent" = 1_u64,"; crates/mu-core/src/session.rs:1891 — ""monotonic_counter.mu.anti_idle.sent" = 1_u64,"; crates/mu-cli/tests/telemetry_engine.rs:502 — "memory.value("mu.commands.dropped", &[world, ("mu.drop.reason", "depth")]),"; crates/mu-cli/tests/telemetry_engine.rs:527 — "&[("mu.world.name", "alpha/aria"), ("mu.drop.reason", "rate")]"; crates/mu-cli/tests/telemetry_engine.rs:705 — "memory.value("mu.commands.dropped", &[("mu.world.name", "alpha/aria")]),"; crates/mu-cli/tests/telemetry_engine.rs:786 — "memory.value("mu.keepalive.sent", &[("mu.world.name", "alpha/aria")]),"; crates/mu-cli/tests/telemetry_engine.rs:812 — "(Some(2), None)" |  | 3 |
| The gauge of the world state | MET | crates/mu-core/src/session.rs:111 — ""gauge.mu.world.state" = value,"; crates/mu-core/src/session.rs:699 — "state_gauge(&session.parts.world, session.gauge_id, start, 1);"; crates/mu-core/src/session.rs:1262 — "state_gauge(self.world(), self.gauge_id, old.state, 0);"; crates/mu-cli/tests/telemetry.rs:1324 — "assert_eq!(world_state(&collector, "disconnected"), Some(1.0));"; crates/mu-cli/tests/telemetry.rs:1332 — "assert_eq!(world_state(&collector, "connected"), Some(0.0));"; crates/mu-cli/tests/telemetry_engine.rs:876 — "(state("reconnecting"), state("connected"))," |  | 3 |
| Metrics of a failing journal | MET | crates/mu-core/src/session.rs:1005 — ""monotonic_counter.mu.journal.failures" = 1_u64,"; crates/mu-core/src/session.rs:1016 — ""monotonic_counter.mu.journal.halts" = 1_u64,"; crates/mu-cli/tests/telemetry_engine.rs:1008 — "assert_eq!(memory.value("mu.journal.failures", &[world]), Some(2));"; crates/mu-cli/tests/telemetry_engine.rs:1022 — "assert_eq!(memory.value("mu.journal.halts", &[world]), Some(1));"; crates/mu-cli/tests/telemetry_engine.rs:1024 — "assert_eq!(memory.value("mu.journal.failures", &[world]), Some(10));" |  | 3 |
| A span and a metric for each fetch of a picture | MET | crates/mu-server/src/images.rs:484 — "mu.world.name = %world,"; crates/mu-server/src/images.rs:514 — ""monotonic_counter.mu.image.fetches" = 1_u64,"; crates/mu-server/src/images/tests.rs:1464 — "spans[0].contains("image.fetch{mu.world.name=alpha/aria mu.image.result=\\"ok\\"}"),"; crates/mu-server/src/images/tests.rs:1484 — "spans[0].contains("mu.image.result=\\"blocked\\" otel.status_code=\\"ERROR\\""),"; crates/mu-server/src/images/tests.rs:1498 — "assert_eq!((spans.len(), counts.len()), (1, 1));" |  | 3 |
| The span of a search carries its counts | MET | crates/mu-server/src/service.rs:1043 — "record_world(portal.ids(), &world);"; crates/mu-server/src/service.rs:1329 — "span.record("mu.search.examined", count(page.examined));"; crates/mu-server/src/service.rs:1331 — "span.record("mu.search.indexed", page.indexed);"; crates/mu-cli/tests/telemetry.rs:1426 — "(Some(Value::IntValue(1)), Some(Value::BoolValue(true)))"; crates/mu-cli/tests/telemetry.rs:1440 — "Some(Value::BoolValue(false))"; crates/mu-cli/tests/telemetry.rs:1464 — "stays_out(&collector, &run, "marker-9c2e");" |  | 3 |
| The metric of the dropped prompts | MET | crates/mu-core/src/session.rs:1251 — ""monotonic_counter.mu.prompts.dropped" = 1_u64,"; crates/mu-core/src/session.rs:2135 — "Inbound::Prompt(prompt) if !has_visible_text(&prompt) => self.dropped_prompt(),"; crates/mu-cli/tests/telemetry_engine.rs:847 — "(Some(2), Some(1))"; crates/mu-cli/tests/telemetry_engine.rs:853 — "assert_eq!(prompts_of(&["HP 10> "]), (None, Some(1)));" |  | 3 |
| A call that the server refuses for its scope leaves a span and a warning | MET | crates/mu-server/src/access.rs:249 — "failed(&span, &error);"; crates/mu-server/src/access.rs:256 — "the server refused a call for its scope: service {service}, method {method}, listener {}, scope {}{device}{end}"; crates/mu-server/src/access/tests.rs:417 — "r#"rpc.connect_rpc.error_code="permission_denied""#,"; crates/mu-server/src/access/tests.rs:443 — "assert!(!log.contains("marker-4b7d"), "{log}");"; crates/mu-server/src/access/tests.rs:446 — "assert!(!spans[0].contains("mu.world"), "{}", spans[0]);"; crates/mu-server/src/access/tests.rs:460 — "assert_eq!(logs.with("WARN"), Vec::<String>::new());" |  | 3 |
| The telemetry holds no presence | MET | crates/mu-server/src/presence/api.rs:48 — "let first = traced(ctx, async {"; crates/mu-server/src/service.rs:710 — "mu.world.name = tracing::field::Empty,"; crates/mu-server/src/service.rs:709 — "mu.device = caller.and_then(Caller::device),"; crates/mu-server/src/presence.rs:464 — ""monotonic_counter.mu.presence.reports" = 1_u64,"; crates/mu-server/src/presence/store.rs:171 — ""the presence file {} moved from the format {from} to the format {FORMAT}, and {} \\"; crates/mu-cli/tests/telemetry.rs:1713 — "assert_eq!(attribute(&report, "mu.world.name"), None);"; crates/mu-cli/tests/telemetry.rs:1717 — "assert!(!has_word(&export, word), "the export holds {word}");"; crates/mu-server/tests/presence.rs:1375 — "assert!(!text.contains("quiet-otter"), "{text}");"; crates/mu-server/tests/presence.rs:1378 — "assert!(!words.any(\|word\| word == "4711"), "{text}");" |  | 3 |
| A rename refuses a name that the journal knows | MET | crates/mu-server/src/store/rename.rs:309 — "{new}: the journal holds the history of an earlier world with this name, so \\"; crates/mu-core/src/journal/file.rs:1452 — "return Err(JournalError::WorldHasEvents(new.clone()));"; crates/mu-core/src/journal/file.rs:1456 — ""DELETE FROM worlds WHERE key = ?1","; crates/mu-core/src/journal/file.rs:1464 — ""UPDATE worlds SET name = ?1 WHERE key = ?2","; crates/mu-core/src/journal.rs:764 — "inner.worlds.remove(new);"; crates/mu-cli/tests/world_rename.rs:928 — ""the journal holds the history of an earlier world with this name, so no world can \\"; crates/mu-cli/tests/world_rename.rs:959 — "json!([{ "name": "alpha/bryn", "id": id, "state": "disconnected" }])"; crates/mu-cli/tests/world_rename.rs:962 — "inputs(&events(&session.server).await, "alpha/bryn"),"; crates/mu-core/src/journal/contract.rs:402 — "assert_eq!(journal.worlds().unwrap(), [(id, bryn.clone())].into());" |  | 3 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| The span of a send | crates/mu-cli/tests/client_library.rs: a_send_makes_a_client_span | covered | pass | 3 |
| The span of a refused call | crates/mu-cli/tests/client_library.rs: a_refused_call_marks_its_span | covered | pass | 3 |
| The span of a refused stream | crates/mu-cli/tests/client_library.rs: a_refused_stream_marks_its_span | covered | pass | 3 |
| The span of a call with no answer | crates/mu-cli/tests/client_library.rs: a_call_with_no_answer_marks_its_span | covered | pass | 3 |
| No text in a field | crates/mu-cli/tests/client_library.rs: a_span_holds_no_text | covered | pass | 3 |
| The id of a world | crates/mu-model/tests/snapshot.rs: the_id_of_a_world | covered | pass | 3 |
| A new list gives another id | crates/mu-model/tests/snapshot.rs: a_new_list_gives_another_id | covered | pass | 3 |
| A server that gives no id | crates/mu-model/tests/snapshot.rs: a_server_that_gives_no_id | covered | pass | 3 |
| The rows of a report | crates/mu-server/tests/presence.rs: the_rows_of_a_report | covered | pass | 3 |
| The records and the positions of the format 1 | crates/mu-server/tests/presence.rs: the_records_and_the_positions_of_the_format_1 | covered | pass | 3 |
| A current world with no event | crates/mu-server/tests/presence.rs: a_current_world_with_no_event | covered | pass | 3 |
| A name that the journal does not hold | crates/mu-server/tests/presence.rs: a_name_that_the_journal_does_not_hold | covered | pass | 3 |
| A removed world that the journal holds | crates/mu-server/tests/presence.rs: a_removed_world_that_the_journal_holds | covered | pass | 3 |
| The copy of the format 1 | crates/mu-server/tests/presence.rs: the_copy_of_the_format_1 | covered | pass | 3 |
| A copy from an earlier start | crates/mu-server/tests/presence.rs: a_copy_from_an_earlier_start | covered | pass | 3 |
| A path that the server cannot write | crates/mu-server/tests/presence.rs: a_path_that_the_server_cannot_write | covered | pass | 3 |
| A file of the current format | crates/mu-server/tests/presence.rs: a_file_of_the_current_format | covered | pass | 3 |
| A current world that another journal does not hold | crates/mu-server/tests/presence.rs: a_current_world_that_another_journal_does_not_hold | partial | pass | 3 |
| A current world after a restore | crates/mu-server/tests/presence.rs: a_current_world_after_a_restore | partial | pass | 3 |
| Two clients of a device after a restore | crates/mu-server/tests/presence.rs: two_clients_of_a_device_after_a_restore | partial | pass | 3 |
| A rename that takes the name of a removed world | crates/mu-server/tests/presence.rs: a_rename_that_takes_the_name_of_a_removed_world | covered | pass | 3 |
| A rename | crates/mu-server/tests/presence.rs: a_renamed_world_keeps_its_positions | covered | pass | 3 |
| The current world of two devices | crates/mu-server/tests/presence.rs: a_renamed_world_is_still_the_current_one | covered | pass | 3 |
| The file at a rename | crates/mu-server/tests/presence.rs: the_file_at_a_rename | covered | pass | 3 |
| The keys of two worlds | crates/mu-cli/tests/journal.rs: the_keys_of_two_worlds | covered | pass | 3 |
| A key outlives a restart | crates/mu-cli/tests/journal.rs: a_key_outlives_a_restart | covered | pass | 3 |
| A loaded world with no event | crates/mu-cli/tests/journal.rs: a_loaded_world_with_no_event | covered | pass | 3 |
| The first event stores the id of the load | crates/mu-core/src/journal/file.rs: the_id_outlives_a_close_of_the_file | covered | pass | 3 |
| A journal file of an older build | crates/mu-cli/tests/journal.rs: a_journal_file_of_an_older_build | covered | pass | 3 |
| A test recomputes the chain | crates/mu-cli/tests/journal.rs: a_test_recomputes_the_chain | covered | pass | 3 |
| A world of a server with no journal file | crates/mu-cli/tests/worlds.rs: a_world_of_a_server_with_no_journal_file | covered | pass | 3 |
| A journal that fails at the start | crates/mu-server/tests/host.rs: a_journal_that_fails_at_the_start | covered | pass | 3 |
| A journal that fails at an add | crates/mu-server/tests/store.rs: a_journal_that_fails_at_an_add | covered | pass | 3 |
| A journal that works again | crates/mu-server/tests/store.rs: a_journal_that_works_again | covered | pass | 3 |
| One world of two with no id | crates/mu-core/tests/portal.rs: one_world_of_two_with_no_id | covered | pass | 3 |
| A world of the backup | crates/mu-cli/tests/journal_backup.rs: a_world_of_the_backup | covered | pass | 3 |
| A client that reads the list | crates/mu-cli/tests/journal_backup.rs: a_client_that_reads_the_list | covered | pass | 3 |
| A world with no event has an id | crates/mu-cli/tests/worlds.rs: a_world_with_no_event_has_an_id | covered | pass | 3 |
| Two worlds | crates/mu-cli/tests/worlds.rs: two_worlds_have_two_ids | covered | pass | 3 |
| The id outlives a restart | crates/mu-cli/tests/worlds.rs: the_id_outlives_a_restart | covered | pass | 3 |
| The id outlives a rename | crates/mu-cli/tests/world_rename.rs: the_id_outlives_a_rename | covered | pass | 3 |
| A world that is removed and added again | crates/mu-cli/tests/worlds.rs: a_world_that_is_removed_and_added_again | covered | pass | 3 |
| The id of an event | crates/mu-cli/tests/worlds.rs: the_id_of_an_event | covered | pass | 3 |
| The id of an added world | crates/mu-cli/tests/worlds.rs: the_id_of_an_added_world | covered | pass | 3 |
| The id of the current world of a device | crates/mu-server/tests/presence.rs: the_id_of_the_current_world_of_a_device | covered | pass | 3 |
| A record with no current world | crates/mu-server/tests/presence.rs: a_record_with_no_current_world | covered | pass | 3 |
| The id in a line of a backup | crates/mu-cli/tests/journal_backup.rs: the_id_in_a_line_of_a_backup | covered | pass | 3 |
| The list as JSON | crates/mu-cli/tests/worlds.rs: the_list_as_json | covered | pass | 3 |
| The state of a connected world | crates/mu-cli/tests/worlds.rs: the_state_of_a_connected_world | covered | pass | 3 |
| No server | crates/mu-cli/tests/worlds.rs: the_list_as_json_with_no_server | covered | pass | 3 |
| The list with no flag | crates/mu-cli/tests/worlds.rs: the_list_with_no_flag | covered | pass | 3 |
| The id of the world in a script of the server | crates/mu-cli/tests/worlds.rs: the_id_of_the_world_in_a_script_of_the_server | covered | pass | 3 |
| The id of the world after a restore | crates/mu-cli/tests/journal_backup.rs: the_id_of_the_world_after_a_restore | covered | pass | 3 |
| A verb with no server | crates/mu-cli/tests/world_input.rs: a_verb_with_no_server | covered | pass | 3 |
| The fields of the world | crates/mu-cli/tests/world_input.rs: the_fields_of_the_world | covered | pass | 3 |
| The old key of the name of the world | crates/mu-cli/tests/world_input.rs: the_old_key_of_the_name_of_the_world | covered | pass | 3 |
| A world with no login | crates/mu-cli/tests/world_input.rs: a_world_with_no_login | covered | pass | 3 |
| The keys of the world table | crates/mu-cli/tests/world_input.rs: the_keys_of_the_world_table | covered | pass | 3 |
| The origin of a line from a client | crates/mu-cli/tests/world_input.rs: the_origin_of_a_line_from_a_client | covered | pass | 3 |
| The origin of a line from a handler | crates/mu-core/tests/scripts.rs: a_script_sees_the_origin_of_a_handler_line | covered | pass | 3 |
| The id on the span of a send | crates/mu-cli/tests/telemetry.rs: the_id_on_the_span_of_a_send | covered | pass | 3 |
| The id on the span of a command and of a connection | crates/mu-cli/tests/telemetry.rs: the_id_on_the_span_of_a_command_and_of_a_connection | covered | pass | 3 |
| The id on a metric of the journal | crates/mu-cli/tests/telemetry.rs: the_id_on_a_metric_of_the_journal | covered | pass | 3 |
| The gauge after a restore | crates/mu-cli/tests/telemetry_engine.rs: the_gauge_after_a_restore | covered | pass | 3 |
| A call for an unknown world | crates/mu-cli/tests/telemetry.rs: a_call_for_an_unknown_world | covered | pass | 3 |
| The span of a Send | crates/mu-cli/tests/telemetry.rs: span_of_a_send | covered | pass | 3 |
| The span of a Subscribe | crates/mu-cli/tests/telemetry.rs: span_of_a_subscribe | covered | pass | 3 |
| A failed call | crates/mu-cli/tests/telemetry.rs: span_of_a_failed_call | covered | pass | 3 |
| A command under its call | crates/mu-cli/tests/telemetry.rs: command_under_its_call | covered | pass | 3 |
| A command of the server | crates/mu-cli/tests/telemetry.rs: command_of_the_server | covered | pass | 3 |
| A command that fails | crates/mu-cli/tests/telemetry.rs: failed_command_span_is_error | covered | pass | 3 |
| The connection of a fake world | crates/mu-cli/tests/telemetry.rs: connection_of_a_fake_world | covered | pass | 3 |
| A connect that fails | crates/mu-cli/tests/telemetry.rs: failed_connect_span_is_error | covered | pass | 3 |
| The game closes the connection | crates/mu-cli/tests/telemetry.rs: closed_connection_span_is_not_error | covered | pass | 3 |
| A connection that is lost | crates/mu-cli/tests/telemetry_engine.rs: lost_connection_span_is_error | covered | pass | 3 |
| A connection that the journal ends | crates/mu-cli/tests/telemetry_engine.rs: journal_halt_span_is_error | covered | pass | 3 |
| The events of a world | crates/mu-cli/tests/telemetry.rs: events_of_a_world | covered | pass | 3 |
| The lag of a subscriber | crates/mu-cli/tests/telemetry.rs: lag_of_a_subscriber | covered | pass | 3 |
| A stream that a lag ended | crates/mu-cli/tests/telemetry_engine.rs: lagged_stream_is_counted | covered | pass | 3 |
| A command past the depth limit | crates/mu-cli/tests/telemetry_engine.rs: command_past_the_depth_limit | covered | pass | 3 |
| A command over the rate | crates/mu-cli/tests/telemetry_engine.rs: command_over_the_rate | covered | pass | 3 |
| Commands at the rate | crates/mu-cli/tests/telemetry_engine.rs: commands_at_the_rate | covered | pass | 3 |
| The keepalive lines | crates/mu-cli/tests/telemetry_engine.rs: keepalive_lines_are_counted | covered | pass | 3 |
| The anti-idle lines | crates/mu-cli/tests/telemetry_engine.rs: anti_idle_lines_are_counted | covered | pass | 3 |
| A world that never connects | crates/mu-cli/tests/telemetry.rs: world_that_never_connects | covered | pass | 3 |
| The state at the stop | crates/mu-cli/tests/telemetry.rs: state_at_the_stop | covered | pass | 3 |
| A world that waits to reconnect | crates/mu-cli/tests/telemetry_engine.rs: gauge_shows_reconnecting | covered | pass | 3 |
| Failed tries of an append | crates/mu-cli/tests/telemetry_engine.rs: failed_tries_are_counted | covered | pass | 3 |
| A world that the journal halted | crates/mu-cli/tests/telemetry_engine.rs: a_halted_world_is_counted | covered | pass | 3 |
| A fetch | crates/mu-server/src/images/tests.rs: a_fetch_has_a_span_and_a_count | covered | pass | 3 |
| A refused address | crates/mu-server/src/images/tests.rs: a_refused_address_marks_the_span | covered | pass | 3 |
| A kept picture | crates/mu-server/src/images/tests.rs: a_kept_picture_has_no_span | covered | pass | 3 |
| The span of a search | crates/mu-cli/tests/telemetry.rs: the_span_of_a_search | covered | pass | 3 |
| A search with a short word | crates/mu-cli/tests/telemetry.rs: a_search_with_a_short_word | covered | pass | 3 |
| Two keepalives and one prompt | crates/mu-cli/tests/telemetry_engine.rs: dropped_prompts_are_counted | covered | pass | 3 |
| A world with no keepalive | crates/mu-cli/tests/telemetry_engine.rs: a_world_with_no_keepalive_counts_no_dropped_prompt | covered | pass | 3 |
| The span of a refused call | crates/mu-server/src/access/tests.rs: a_refused_call_leaves_a_span | covered | pass | 3 |
| The warning of a refused call | crates/mu-server/src/access/tests.rs: the_warning_of_a_refusal_holds_no_text | covered | pass | 3 |
| An allowed call writes no warning | crates/mu-server/src/access/tests.rs: an_allowed_call_writes_no_warning | covered | pass | 3 |
| A report in the export | crates/mu-cli/tests/telemetry.rs: a_report_leaves_no_trace_in_the_export | covered | pass | 3 |
| The history of a removed world | crates/mu-cli/tests/world_rename.rs: the_history_of_a_removed_world_is_refused | covered | pass | 3 |
| The name of a removed world with no event | crates/mu-cli/tests/world_rename.rs: the_name_of_a_removed_world_with_no_event | covered | pass | 3 |

### Not run

None.

## Verification runs

- exit 0: `git merge-base --is-ancestor origin/main HEAD` (round 3)
- exit 0: `test -s crates/mu-cli/tests/fixtures/journal-format-4.db.hex` (round 3)
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(id) | test(journal)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(rename)'` (round 3)
- exit 0: `cargo nextest run -p mu-core -p mu-proto -p mu-server -p mu-cli --locked -E 'test(backup) | test(journal) | test(number)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(cell) | test(refresh) | test(journal) | test(world)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --locked --test host --test store` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test worlds --test world_rename --test journal --test journal_backup` (round 3)
- exit 0: `cargo nextest run -p mu-model -p mu-tui --locked` (round 3)
- exit 0: `cargo nextest run -p mu-identity -p mu-config -p mu-core --locked -E 'test(copy) | test(part) | test(format) | test(migrat)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --locked --test presence` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test worlds --test world_rename` (round 3)
- exit 0: `cargo nextest run -p mu-core -p mu-cli --locked -E 'test(world) | test(lua) | test(origin) | test(server)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test telemetry --test telemetry_engine --test client_library && cargo nextest run -p mu-server -p mu-core -p mu-client --locked` (round 3)
- exit 0: `cargo nextest run -p mu-cli --locked --test journal_backup --test telemetry_engine && cargo nextest run -p mu-server --locked --test presence` (round 3)
- exit 0: `mise run lint:changes` (round 3)
- exit 0: `cargo clippy --workspace --all-targets --locked -- -D warnings` (round 3)
- exit 0: `mise run check && mise run docs:check` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client_library --locked -E 'test(=a_send_makes_a_client_span)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client_library --locked -E 'test(=a_refused_call_marks_its_span)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client_library --locked -E 'test(=a_refused_stream_marks_its_span)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client_library --locked -E 'test(=a_call_with_no_answer_marks_its_span)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client_library --locked -E 'test(=a_span_holds_no_text)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test snapshot --locked -E 'test(=the_id_of_a_world)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test snapshot --locked -E 'test(=a_new_list_gives_another_id)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test snapshot --locked -E 'test(=a_server_that_gives_no_id)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=the_rows_of_a_report)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=the_records_and_the_positions_of_the_format_1)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=a_current_world_with_no_event)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=a_name_that_the_journal_does_not_hold)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=a_removed_world_that_the_journal_holds)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=the_copy_of_the_format_1)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=a_copy_from_an_earlier_start)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=a_path_that_the_server_cannot_write)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=a_file_of_the_current_format)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=a_current_world_that_another_journal_does_not_hold)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=a_current_world_after_a_restore)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=two_clients_of_a_device_after_a_restore)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=a_rename_that_takes_the_name_of_a_removed_world)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=a_renamed_world_keeps_its_positions)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=a_renamed_world_is_still_the_current_one)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=the_file_at_a_rename)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=the_keys_of_two_worlds)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=a_key_outlives_a_restart)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=a_loaded_world_with_no_event)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/(^|::)the_id_outlives_a_close_of_the_file$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=a_journal_file_of_an_older_build)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=a_test_recomputes_the_chain)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=a_world_of_a_server_with_no_journal_file)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --test host --locked -E 'test(=a_journal_that_fails_at_the_start)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --test store --locked -E 'test(=a_journal_that_fails_at_an_add)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --test store --locked -E 'test(=a_journal_that_works_again)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --test portal --locked -E 'test(=one_world_of_two_with_no_id)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_world_of_the_backup)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_client_that_reads_the_list)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=a_world_with_no_event_has_an_id)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=two_worlds_have_two_ids)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=the_id_outlives_a_restart)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=the_id_outlives_a_rename)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=a_world_that_is_removed_and_added_again)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=the_id_of_an_event)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=the_id_of_an_added_world)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=the_id_of_the_current_world_of_a_device)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=a_record_with_no_current_world)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=the_id_in_a_line_of_a_backup)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=the_list_as_json)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=the_state_of_a_connected_world)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=the_list_as_json_with_no_server)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=the_list_with_no_flag)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=the_id_of_the_world_in_a_script_of_the_server)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=the_id_of_the_world_after_a_restore)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_verb_with_no_server)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=the_fields_of_the_world)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=the_old_key_of_the_name_of_the_world)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_world_with_no_login)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=the_keys_of_the_world_table)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=the_origin_of_a_line_from_a_client)'` (round 3)
- exit 0: `cargo nextest run -p mu-core --test scripts --locked -E 'test(=a_script_sees_the_origin_of_a_handler_line)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=the_id_on_the_span_of_a_send)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=the_id_on_the_span_of_a_command_and_of_a_connection)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=the_id_on_a_metric_of_the_journal)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test telemetry_engine --locked -E 'test(=the_gauge_after_a_restore)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=a_call_for_an_unknown_world)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=span_of_a_send)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=span_of_a_subscribe)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=span_of_a_failed_call)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=command_under_its_call)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=command_of_the_server)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=failed_command_span_is_error)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=connection_of_a_fake_world)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=failed_connect_span_is_error)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=closed_connection_span_is_not_error)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test telemetry_engine --locked -E 'test(=lost_connection_span_is_error)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test telemetry_engine --locked -E 'test(=journal_halt_span_is_error)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=events_of_a_world)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=lag_of_a_subscriber)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test telemetry_engine --locked -E 'test(=lagged_stream_is_counted)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test telemetry_engine --locked -E 'test(=command_past_the_depth_limit)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test telemetry_engine --locked -E 'test(=command_over_the_rate)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test telemetry_engine --locked -E 'test(=commands_at_the_rate)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test telemetry_engine --locked -E 'test(=keepalive_lines_are_counted)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test telemetry_engine --locked -E 'test(=anti_idle_lines_are_counted)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=world_that_never_connects)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=state_at_the_stop)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test telemetry_engine --locked -E 'test(=gauge_shows_reconnecting)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test telemetry_engine --locked -E 'test(=failed_tries_are_counted)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test telemetry_engine --locked -E 'test(=a_halted_world_is_counted)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)a_fetch_has_a_span_and_a_count$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)a_refused_address_marks_the_span$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)a_kept_picture_has_no_span$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=the_span_of_a_search)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=a_search_with_a_short_word)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test telemetry_engine --locked -E 'test(=dropped_prompts_are_counted)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test telemetry_engine --locked -E 'test(=a_world_with_no_keepalive_counts_no_dropped_prompt)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)a_refused_call_leaves_a_span$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)the_warning_of_a_refusal_holds_no_text$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)an_allowed_call_writes_no_warning$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=a_report_leaves_no_trace_in_the_export)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=the_history_of_a_removed_world_is_refused)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=the_name_of_a_removed_world_with_no_event)'` (round 3)

## Dropped

None.

## Lens notes

- verify: Every read check of tasks.md holds: journal-storage, journal-backup, ids-and-names, glossary, stored-data, presence, devices, configuration (two checks), decisions/telemetry, guides/telemetry and the change note.
- verify: docs/src/content/docs/decisions/journal-storage.md line 35 still says that the table worlds holds one row for each world that has an event. Line 61 of the same page says that a world with no event has a row too, and the code agrees with line 61.
- verify: This batch checked D14 for mu-client only. The other batches check the other decisions and the invariants with their requirements.
- verify: No task is open in apply.json, and no row of prior.json is raised again.
- verify: The accessor World::id of crates/mu-model/src/state/session.rs has one reader in the core, world_info of state.rs. So the core still names a world by its name in each command and each request, as D11 says.
- verify: unlisted-edge: a copy <journal>.presence.format-1 of the right kind and format that the group or others can read stops the move, because keep_copy checks it as a private file. D7 asks for a private file there, so this follows the design.
- verify: The code fix of the row R-12 is at presence.rs line 651. The finding ver-3 is about its test and not about the code.
- verify: The comment of WatchConfigResponse.list_changes in portal.proto lists what counts as a change of the list, and it does not name a restore.
- verify: No test runs the mu binary with a journal that cannot store an id. The exit status 1 and the one line on stderr were read in the code: serve_worlds gives the text of ServeError to fail in crates/mu-cli/src/server.rs.
- verify: This is batch 4, so the read checks of tasks.md were not judged here.
- verify: This batch read the decisions and the code that its four requirements rest on: D1, D3, D4, D5, D9, D10 and D12. The other batches grade the requirements of the other decisions.
- verify: The page decisions/ids-and-names.md says that each answer that names a world holds the id beside the name, with an event and a change of a world in its list. The empty fields of ver-1 and ver-2 contradict that sentence too.
- verify: ver-1 needs a script that freezes its own `mu.world` and a restore that changes the id. A script that does not freeze the table reads the new id. The behavior comes from a read of the code and of the pinned mlua and Luau sources, and no run showed it.
- verify: The update of the id after a restore is stated by the first requirement alone, so ver-1 lowers that grade and not the grade of 'A script knows its world and the origin of a line'.
- verify: unlisted-edge: the span of a successful AddWorld for a new world has mu.world.name and no mu.world.id. The handler marks the span before the add (crates/mu-server/src/service.rs:1710), when the world is not listed, and does not mark it again. The grade reads 'a listed world' as listed when the call names it, as D14 does for mark_world. If the owner wants the id there, the handler can call record_world again after the add.
- verify: No test reads mu.world.id on the span image.fetch or on the sum mu.image.fetches. The tests in crates/mu-server/src/images/tests.rs use Images with no registry of ids. No scenario asks for it, and the code writes the id at crates/mu-server/src/images.rs:485 and :512.
- verify: The handler of ReportPresence never calls mark_world or record_world, which are the only writers of mu.world.name and mu.world.id on the span of a call. The test reports the current world alpha/aria, so its assertion on mu.world.name fails if the handler records the world.
- verify: The new log line of the move of the presence file holds the path, the two formats and a count of the values that went, and no world, position, time or device name.
- verify: This batch read decision D5 and the parts of D1, D3 and D12 that a rename uses. The other batches read the rest of the decisions, the invariants and the changed tests of their requirements.
- verify: The end-to-end test does not read that the id of the removed world is gone. The contract test a_rename_takes_the_name_of_a_world_with_no_event reads it for the journal in memory and for the journal file, through Journal::worlds.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/lua-scripts/spec.md","Requirement: The key id of mu.world holds the id of the world"],"WHEN a restore gives the world another id, the script SHALL read the new id from its next line on."] | resolved | resolved in round 3 from fixed f1e25d3c7815f496de8acf6d425b3e779ba90946 | 1 |  |  | pap-1: The function that D6 names for the script load after a restore loads nothing: apply_scripts goes through Served::swap, which returns early when the scripts are the same, and a restore changes only the id. If one script of the world fails to load, swap also keeps the old hooks, which hold the old id.; ped-4: No test restores a backup for a world with one script that does not load. The function that apply_scripts uses is Served::swap: it does nothing for equal scripts, and after one failed script it keeps the old hooks. If D6 follows it, the good scripts of that world keep the id from before the restore. |
| R-2 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/ids-and-names/spec.md","Requirement: Each answer of the API that names a world gives its id"],"Each message of the API that the server sends and that names a loaded world SHALL hold the id of that world beside its name."] | resolved | resolved in round 3 from fixed f1e25d3c7815f496de8acf6d425b3e779ba90946 | 1 |  | severity? should-fix 0.78 | The requirement asks for the id in each message that names a loaded world, but D10 gives none to StopServerResponse and RestartServerResponse, whose field live_worlds lists the names of loaded worlds. |
| R-3 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D6: The ids after a restore"],"The store builds the scripts of each applied world again"] | resolved | resolved in round 3 from fixed f1e25d3c7815f496de8acf6d425b3e779ba90946 | 1 |  |  | D6 takes the applied worlds for each world with scripts, which is not so in the code. The applied set holds the configured worlds and no fake world, but a fake world runs the global scripts, so its mu.world.id keeps the id from before the restore. |
| R-4 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D13: Lua"],"The store asks `Journal::world_id` for the name before it builds the Lua state of a world"] | resolved | resolved in round 3 from fixed f1e25d3c7815f496de8acf6d425b3e779ba90946 | 1 |  |  | D13 and D4 do not fit the start in the code. Host::serve builds the Lua state of each world before it picks the journal and before it calls serve, where D4 puts the first request for the ids. The Store holds no journal, and the host, not the store, loads the scripts of a fake world. So the first world_id runs where no ServeError::WorldId can come out. |
| R-5 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D12: `mu world list --json`"],"The value of `state` is the word that `mu server status` prints for a world."] | resolved | resolved in round 3 from fixed f1e25d3c7815f496de8acf6d425b3e779ba90946 | 1 |  |  | pap-5: D12 takes the value of state from the word that mu server status prints for a world, but that verb prints no state of a world. It prints only the count of the connected worlds, so the four values of the JSON output are not defined.; pfi-3: D12 takes the `state` word from `mu server status`, which prints no word for a world, only a count. So the builder has no named source and can write another list of the words that `WorldState::name` and `WorldStatus::name` already hold. |
| R-6 | 1 | 3 | should-fix | in-change | next-change | ["artifact",["tasks.md","10. The whole change"],"Make sure that each hit that stays is in that list."] | resolved | resolved in round 3 from fixed f1e25d3c7815f496de8acf6d425b3e779ba90946 | 1 |  | scope? deviates-design 0.65; severity? blocker 0.84 | Task 10.1 lists the hits of the search for world key that can stay, but the list does not fit the specs at head. The hash chain requirement of event-journal says world key in its text and in a step, no delta changes it, and the spec journal-backup says it too. So the task cannot pass as written, and the spec keeps the old word. |
| R-7 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/event-journal/spec.md","Scenario: A journal that fails at an add"],"the answer holds a failure that names the journal, and `ListWorlds` does not hold `alpha/aria`"] | resolved | resolved in round 3 from fixed f1e25d3c7815f496de8acf6d425b3e779ba90946 | 1 |  | severity? suggestion 0.70 | The covering test of the scenario 'A journal that fails at an add' runs on Portal in mu-core, so it reads neither the answer of AddWorld nor ListWorlds. Today the store reports Added beside the failure for each failed portal.add, and no planned test fails if store.rs keeps that. |
| R-8 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["tasks.md","8. The telemetry"],"-E 'test(telemetry) \| test(span) \| test(metric)'"] | resolved | resolved in round 3 from fixed f1e25d3c7815f496de8acf6d425b3e779ba90946 | 1 |  |  | The filter of task 8.1 does not run most of the tests that prove its scenarios. A test() filter of nextest matches the name of a test and not its file, so the new a_call_for_an_unknown_world and existing tests such as events_of_a_world, gauge_shows_reconnecting and failed_tries_are_counted are left out. |
| R-9 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/telemetry/spec.md","Requirement: The gauge of the world state"],"Its value SHALL be 1 for the current state of the world, and 0 for each state that it left."] | resolved | resolved in round 3 from fixed f1e25d3c7815f496de8acf6d425b3e779ba90946 | 1 |  |  | After a restore the gauge mu.world.state keeps the value 1 for `disconnected` under the old id of the world. The session records the 1 at its start with the id of the load, refresh_ids then changes the id, and each later 0 goes out under the new id. No decision and no task clears the old series. |
| R-10 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D3: The portal keeps the id of each listed world"],"For a caller that did not ask first, a world with no id gets one error in the log and is not listed."] | resolved | resolved in round 3 from fixed f1e25d3c7815f496de8acf6d425b3e779ba90946 | 1 |  |  | D3 gives Portal::start its own guard for a world with no id, and no task tests it. The test of I3 fails an add only, and the start test of task 3.2 stops in serve before Portal::start runs. |
| R-11 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/event-journal/spec.md","Requirement: The server lists a world only with an id"],"the answer or the notice of the load SHALL say that the journal failed"] | resolved | resolved in round 3 from fixed f1e25d3c7815f496de8acf6d425b3e779ba90946 | 1 |  |  | After a load that failed because of the journal, the applied set of the store still holds the world. The next reload finds no difference and never lists the world, also when the journal works again. If its file changes, the reload takes the branch Change, which drops the error of portal.add and reports Changed. |
| R-12 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/device-presence/spec.md","Scenario: A current world after a restore"],"the record of `desk` has no current world, until `desk` reports again"] | resolved | resolved in round 3 from fixed f1e25d3c7815f496de8acf6d425b3e779ba90946 | 1 |  |  | D9 drops the current world of each record after a restore, but not the one that each attached client holds. When one of two clients of a device detaches, settle copies the world of the other client into the record, so the dropped id comes back. The planned test has one client. |
| R-13 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/event-journal/spec.md","Scenario: A journal file of an older build"],"a journal file of the format 4 that an older build wrote, with events of `alpha/aria` under the key `<id>`"] | resolved | resolved in round 3 from fixed f1e25d3c7815f496de8acf6d425b3e779ba90946 | 1 |  |  | The test a_journal_file_of_an_older_build has no source for a file of an older build. The fixtures hold journal files of the formats 1 to 3 and none of the format 4, and task 3.3 names none. If the test writes the file with the new build, it proves only that the build reads its own file. |
| R-14 | 1 | 3 | should-fix | deviates-design | wrong-behaviour | ["artifact",["design.md","D7: `private_file` takes a list that is not static, and makes the copy"],"For a missing or an empty copy, it makes the file with `create_new` and the mode 0600"] | resolved | resolved in round 3 from fixed f1e25d3c7815f496de8acf6d425b3e779ba90946 | 1 |  |  | D7 adds a second copy-before-migration to `<path>.format-<n>` and drops the `.part`-then-rename of the journal's copy, so a stop during `VACUUM INTO` leaves a partial file at the final copy path. Reuse does not name the journal routine. |
| R-15 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D6: The ids after a restore"],"with the function that `apply_scripts` uses for a changed script, and gives them to the portal with `Portal::set_hooks`."] | resolved | resolved in round 3 from fixed f1e25d3c7815f496de8acf6d425b3e779ba90946 | 1 |  | severity? blocker 0.68 | The pattern that D6 and Reuse name for the reload of scripts cannot do it: `Served::swap`, which `apply_scripts` uses, returns early for unchanged scripts, and `with_hooks` builds the setup of a world, not a reload. After a restore no Lua state gets the new id. |
| R-16 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D6: The ids after a restore"],"gives them to the portal with `Portal::set_hooks`"] | resolved | resolved in round 3 from fixed f1e25d3c7815f496de8acf6d425b3e779ba90946 | 1 |  | severity? should-fix 0.64 | A server that waits for a restore keeps the notes of the first script load until the release. The second load of D6 adds its own notes to that list, so each script error and each log line of a load is recorded two times after a restore. |
| R-17 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D6: The ids after a restore"],"runs these steps before it releases the portal"] | resolved | resolved in round 3 from fixed f1e25d3c7815f496de8acf6d425b3e779ba90946 | 1 |  | severity? should-fix 0.75 | The load of the scripts at a restore records each note of a load two times. A held session keeps the notes of the first load and adds those of the new load, and the release records both. So a world with a script that does not load gets two script errors after a restore. |
| R-18 | 1 | 3 | suggestion | in-change |  | ["artifact",["design.md","D5: A rename in the journal"],"If the new name has a row and no event, the journal deletes that row and then gives the name to the row of the old name"] | resolved | resolved in round 3 from fixed f1e25d3c7815f496de8acf6d425b3e779ba90946 | 1 |  | severity? should-fix 0.74 | A rename can drop the id of a removed world with no event while a record of the presence still holds that id as its current world. The presence drops an unknown id only at a load or a restore, so until the next start an answer has an id with no name, and D9 does not say what it writes. |
| R-19 | 3 | 3 | blocker | in-change | unmet-requirement | ["path","crates/mu-client/src/presence.rs",170] | fixed | 0b08ddd5c015548f75b6b48cdd4967bc96fa2f3a | 3 |  | severity? should-fix 0.74 | The modified requirement asks for one client span for each call of the API, but PortalClient::report_presence calls ReportPresence with no call_span and no ended. So the call has no span of the kind client, and a refusal of it marks none. The code is older than this change, and D13 of the archived change presence chose it, but the delta states the sentence again with no exception. |
| R-20 | 3 | 3 | blocker | in-change | false-test | ["path","crates/mu-server/tests/presence.rs",957] | fixed | 7e97e95b6e0a8bc88247fbaf2f7e089eaa4f60a8 | 3 |  |  | The test of the scenario 'A current world that another journal does not hold' passes when the drop at the load is removed. It reads the record only through WatchPresence, and Inner::seen gives no world for an id that the journal does not hold. So a record that keeps the old id in memory and in the file gives the same answer. |
| R-21 | 3 | 3 | blocker | in-change | false-test | ["path","crates/mu-server/tests/presence.rs",1169] | fixed | 7e97e95b6e0a8bc88247fbaf2f7e089eaa4f60a8 | 3 |  |  | The test of the scenario 'A current world after a restore' passes when Inner::follow does not clear the current world of a record. After the restore the journal does not hold the old id, so the filter named() of the answer gives an empty current world for a record that still has the old id. |
| R-22 | 3 | 3 | blocker | in-change | false-test | ["path","crates/mu-server/tests/presence.rs",1200] | fixed | 7e97e95b6e0a8bc88247fbaf2f7e089eaa4f60a8 | 3 |  |  | The test of the scenario 'Two clients of a device after a restore' passes when follow does not clear the current world of an attached client, which is the code it is for. When the first client leaves, settle then puts the old id back into the record, and the filter named() of the answer hides it. |
| R-23 | 3 | 3 | blocker | in-change | unmet-requirement | ["path","crates/mu-core/src/portal.rs",514] | fixed | 7e97e95b6e0a8bc88247fbaf2f7e089eaa4f60a8 | 3 |  | severity? should-fix 0.63 | A restore counts a change of the list only if the id of a loaded world changed. With no loaded world, or with loaded worlds that already have the ids of the backup, the count stays and no stream of WatchConfig gets a message. The requirement and D6 state the count for each restore, with no condition. |
| R-24 | 3 | 3 | blocker | in-change | unmet-requirement | ["path","crates/mu-server/src/service.rs",636] | fixed | 7e97e95b6e0a8bc88247fbaf2f7e089eaa4f60a8 | 3 |  |  | The WorldChange of a removed world names the world and gives an empty world_id. The session takes the cell out of the registry before it answers the retire, and world_change reads the registry only after that. This holds for the answer of RemoveWorld and for a removed world in the answer of ReloadConfig. The requirement states no exception, and design.md records none. |
| R-25 | 3 | 3 | blocker | deviates-design | unmet-requirement | ["path","crates/mu-server/src/service.rs",303] | fixed | 7e97e95b6e0a8bc88247fbaf2f7e089eaa4f60a8 | 3 |  | severity? should-fix 0.60 | An Event of a world that the server does not list names the world and gives an empty world_id, in Subscribe and in SearchLines. The journal keeps the events and the id of a removed world, but both handlers read the id only from the registry of the listed worlds. The requirement states no exception, and design.md records none. |
| R-26 | 3 | 3 | blocker | in-change | unmet-requirement | ["path","crates/mu-core/src/lua.rs",550] | fixed | 7e97e95b6e0a8bc88247fbaf2f7e089eaa4f60a8 | 3 |  |  | A script that runs `table.freeze(mu.world)` keeps the id from before a restore for the life of its Lua state. `raw_set` of mlua refuses a read-only table, `write_id` drops that error, and it then stores the new id as written, so no later line tries again and nothing is logged. The comment beside it says that only a lack of memory can fail the set. The same skip of a retry follows a set that fails for memory. |
| R-27 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The client library makes a span for each call"] | fixed | 0b08ddd5c015548f75b6b48cdd4967bc96fa2f3a | 3 |  |  | the requirement 'The client library makes a span for each call' is PARTIAL: The sentence is: 'mu-client SHALL make one span of the kind client for each call of the API'. The call ReportPresence of PortalClient::report_presence makes no span. All five scenarios hold with tests that passed, and the rename to mu.world.name is complete in mu-client. The gap is older than this change: the archived change presence decided it in its D13, and no spec states the exception. One sentence in the delta closes it. |
| R-28 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A value with an id that the journal does not hold goes"] | fixed | 7e97e95b6e0a8bc88247fbaf2f7e089eaa4f60a8 | 3 |  |  | the requirement 'A value with an id that the journal does not hold goes' is PARTIAL: The code holds: Inner::follow drops the values, and an answer filters each unknown id. But no test fails when the drop of the current world is removed, for a record or for an attached client. The tests of three of the four scenarios read only the answer of WatchPresence, where the filter named() hides an id that stayed. See ver-1, ver-2 and ver-3. An assertion on the rows of the presence file closes the gap. |
| R-29 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A restore gives each world the id of the backup"] | fixed | 7e97e95b6e0a8bc88247fbaf2f7e089eaa4f60a8 | 3 |  |  | the requirement 'A restore gives each world the id of the backup' is PARTIAL: The ids hold, and both scenarios have a test that fails without its behavior. The code breaks this part of the sentence: "The server SHALL then count one change of the list of the worlds in each stream of `WatchConfig`". Input: a server with --wait-for-restore and no loaded world, with an open WatchConfig stream, restores a backup with events. Portal::refresh_ids finds no changed id and skips the count, so the stream gets no message. The same holds if each loaded world already has the id of the backup. |
| R-30 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The API gives the id of a world beside its name"] | fixed | 7e97e95b6e0a8bc88247fbaf2f7e089eaa4f60a8 | 3 |  |  | the requirement 'The API gives the id of a world beside its name' is PARTIAL: The five scenarios hold and have tests. The code breaks the sentence "Seven messages of the API SHALL hold the id of the world that they name, beside its name." Input 1: RemoveWorld for the disconnected world alpha/bryn answers a WorldChange with world alpha/bryn and an empty world_id (ver-1). Input 2: after that remove, Subscribe from 1 gives the old events of alpha/bryn with an empty world_id (ver-2). The section Not covered of design.md lists neither input. Fix the code, or state the exception for a world that the server does not list in the requirement. |
| R-31 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The key id of mu.world holds the id of the world"] | fixed | 7e97e95b6e0a8bc88247fbaf2f7e089eaa4f60a8 | 3 |  |  | the requirement 'The key id of mu.world holds the id of the world' is PARTIAL: All three scenarios hold and have a test that fails without the behavior. The sentence "WHEN a restore gives the world another id, the script SHALL read the new id from its next line on." fails for one input: a script that runs `table.freeze(mu.world)` at its load. The write of the new id into the read-only table fails, `write_id` drops the error and marks the id as written, so the script reads the old id until its scripts load again. ver-1 names the lines. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .changes/unreleased/Changed-20261227-112723.133.yaml | 57e6e2192bb190fd5867781d357f5be3d3823f15 | sha256:17f1b6d21a84b70d5df8150b944e70adcc6b3ea3eebebcbde3b6cdf00e3ceeec |
| crates/mu-cli/src/backup_format.rs | 57076eb0e1f56c4dd8a271ffc71b9faa3a22fd5b | sha256:175510da66e076ba623e4d936c7822aa96f2bc1ab7896a6ed29fc2420d1c06b3 |
| crates/mu-cli/src/world.rs | 3d31427f9045aeeaa73bf82524aa08b27abe99a3 | sha256:f7e2b6b046f42ea770aad9d49f808a44e52f2fe5a3f96e855ff3041357f81676 |
| crates/mu-cli/tests/client_library.rs | 2651a4cf53151a21a1b2ad6610625d52ac7f174f | sha256:20bbc6ec861817dcf61e071c3da86e364483221c049c22951ebe4722df55b8e7 |
| crates/mu-cli/tests/fixtures/journal-format-4.db.hex | 04851bf2addd20376bde0cac88a8018c25be8fc9 | sha256:ac7a03d24cc33e77a86197768b2af18f60ea38faa797937467013be33f38bd32 |
| crates/mu-cli/tests/journal.rs | 256acab28fd3a5c2c81ec428394af8ce298c1fa3 | sha256:02f813bdd0a822533eeff4712796d0e0353e965c8329d3312424aa99c06dc6a0 |
| crates/mu-cli/tests/journal_backup.rs | 677d7f69edd3445fcc694b0669a4988654a5c5ed | sha256:fbd13a872d490a0f26600ceea3908a5330416fcd0f4c418add75413f7790f8da |
| crates/mu-cli/tests/support/mod.rs | d2cfc4cd4e1e4969cc7988a943cc570cda0bec7d | sha256:5bf43e8b961d8fa061e240046bb92206727ea9a2af507badd61d70260a0d344d |
| crates/mu-cli/tests/telemetry.rs | 2e66030a929a5e127c4ad3084268d80e6744455e | sha256:7b141cf483d72cefef45979b5394b5517ad260282330c6909aeae37987d5009a |
| crates/mu-cli/tests/telemetry_engine.rs | 1e831176f0793c110c599e17f7c1e14318b20ff8 | sha256:7f84740f285277c33f3ca750b93db5b3ee43295ba677bc3251bea80f9ffc4b38 |
| crates/mu-cli/tests/world_input.rs | e8da116f1c8ec6a585566684fea44273f4ce9eaa | sha256:334b915893ef4282d283cafde6dbffd797e65dbec6fd034aa498b9bf227a3f56 |
| crates/mu-cli/tests/world_rename.rs | aa10e22e92233fb3f903e9c204bc4b9c4c16fdd1 | sha256:9e779cbd2aaaab2657095a7a80539d20bef1e427ac251a7ac2d016f417007a29 |
| crates/mu-cli/tests/worlds.rs | 4da6cdfaff478a1f29520b994d44305ff5b4ce2e | sha256:75fed2fc9dccf4738f97f7b4d998cb5117c9224aec44f8cec77b427955c4ff5b |
| crates/mu-client/src/telemetry.rs | db0cefc9cfb42bb970383b80b9b1a6d4410ca926 | sha256:60d72ab52254ebcd919797d27a34336745ee01f8414c74da22114093b2dcaca2 |
| crates/mu-config/src/format_copy.rs | fc94b77d12533450239e191d12c3995088a6badd | sha256:3236e96d30ebb744442e89f639e9550bad33bc2b99b26529954f5340bc92ba30 |
| crates/mu-config/src/lib.rs | ea562a86447bb5ec1dd08120a032cbfe7fefc452 | sha256:74556bd2b4286704c0730de8baa2a65ce282995cf234e9a06b4d2a8db0c69482 |
| crates/mu-core/src/journal.rs | ac0a5c9d99c0c64a757948207148099a069ba6b3 | sha256:297db654eec33f1c356a74d8c6d40c30c11a6350bb2b402cf7bcd5b51a07d024 |
| crates/mu-core/src/journal/contract.rs | a4e74eecc38a7d34d2a22508ed76dec16e8b0427 | sha256:df8d3532057e8d269c14fc4e65284699ec6b965c4d6e92c6a45cfce3a7a3e05c |
| crates/mu-core/src/journal/file.rs | 8a5d771cf374de8386da7b8b2502b2d33cbf85b8 | sha256:a4a4f235838ff3c4dc67dc856f6c6fcd77fe237bc39b39cea6b24e5725deb672 |
| crates/mu-core/src/journal/migrate.rs | bd2967256e2d621f8ccd298c405f45403c2776b4 | sha256:78abfab1633c10cbc6b819e906f0c3f828ba0584e1e7b966002abb28efdf2e05 |
| crates/mu-core/src/lib.rs | 0c1e9d96a4874fc93ab8b13938ad067415466cfa | sha256:892648ceb2f31701a33f73501ae8190d8879be14d26059debec7962fc2ae236b |
| crates/mu-core/src/lua.rs | 0f1daf9fb336a91dc5417a40f10e5457fdf5a4e3 | sha256:3355c443b9f16e5357954ace24dd563b82ea0341a01f0c15ccee89b736ea83cf |
| crates/mu-core/src/portal.rs | 686215fd07fa807a3466358b56efbd7d227769a1 | sha256:599296f88f75e43365a6e4cd2cbc4018b73958ea3b64c07187dbd4513899b9ce |
| crates/mu-core/src/registry.rs | 077aaa8ec7b510a714ad3f3183931d7bf2939ee8 | sha256:fd7f94756353b4242e3e61bddb2d39eb734a74b634dccd9189a29cab803add81 |
| crates/mu-core/src/session.rs | 0521abb06a75496c6f6b7244409aaf57bd0617e5 | sha256:983412a892d6987e3466a4fc5e60acf0f6eb9c2deef4cfdb568d9c3b087671b9 |
| crates/mu-core/src/world_ids.rs | 94303045b4ff035ac64abb438920327055b012fb | sha256:f5bf3f2d62d9212ae919f6e93c1cbc3b61f5a3596d8de7960ca956b947c043e4 |
| crates/mu-core/tests/hook_contract.rs | 9cb8c9d9ba0d5557fccc1ad3c34bc43c3e329d61 | sha256:dced1b8a9c6d6ff4b1a8c584862661003326d98dbbcda2020b48e18a11fedea3 |
| crates/mu-core/tests/portal.rs | 2dbc06605b145e6fce676b43a6484454807ddb50 | sha256:28db87daf28f23beb4083e032e8ee38e4df8f47495a28d65c12fb0d2743b2adb |
| crates/mu-core/tests/scripts.rs | aa823119ac16e9d9f1012a2d1ec8f468c8d74ec6 | sha256:dced1b8a9c6d6ff4b1a8c584862661003326d98dbbcda2020b48e18a11fedea3 |
| crates/mu-core/tests/support/mod.rs | a506742b0bc3d594a51bd6ca0552dcbd7e8c9677 | sha256:f6a818eab15a9e581f630f2832b1e5f0491c613c1e5269ce0378b3cd6302be20 |
| crates/mu-identity/src/private_file.rs | 0ae9da7a7a18ed6069b3c4625dcc65d66002dba8 | sha256:a0e6c60f0c6784dbcaaffc78deb463b64f80d75ae3d5f1f50e36d8ae7d2b8ea5 |
| crates/mu-model/src/edge.rs | 11d847b387d589b5e10891148561b304502674bb | sha256:d15df419ac3cb913d77dc1c91127a75f76bdb0d83660be7f3292006cf69ce637 |
| crates/mu-model/src/state.rs | 2dea59dfd86cf7e401168aae7cd23fdb614d903c | sha256:62a8a725e36ff459805c086f2fef1440747124f1067a1014dc34737c66feda19 |
| crates/mu-model/src/state/session.rs | 169d76a5f9c0e9677b11815f68c51ff25035cfb0 | sha256:c1150f1700a67ee76a15201d296e863217d9ee2fa5969b78f79e33cc1451016f |
| crates/mu-model/src/state/tests.rs | 919d7c37c35dc7a5e5ef34e5dd9a6b391b2dd028 | sha256:4e79d36fc39bface3b7539db017e80c94d717fee9910d0268e1415bc816e9f7d |
| crates/mu-model/tests/snapshot.rs | 9b82a3e28be0ef6fbdc4895181fe7b970b012041 | sha256:8555bddb2506ce1e00ce169fb8acdb9ea05d6480984dd4be856fdd2bf0a2d13b |
| crates/mu-proto/proto/mu/v1/portal.proto | ad5b7afeee40664ad9a020177c8f92afd526a587 | sha256:1ad74b44bdfe770d014a1ee1447139624a13bd74c2e5050bdc62c42fb252d85d |
| crates/mu-proto/src/lib.rs | 9703c7fdbcad74be6e83d63e786133ad9adb2620 | sha256:be7918b333b304ba26ccbabb3ec38ccefd6e877c02180ebd4e5abb36104eddd0 |
| crates/mu-server/src/backup.rs | 0de95daca2263e8ab2f0dca86c097a24685e58e6 | sha256:2eb2e54067c430231d292f26953fb65a79470697309a26669a08f6f5baf7596e |
| crates/mu-server/src/convert.rs | 43ac728c4a9767f9e1d70ec8c7a17d109eb02a6d | sha256:e470f8d7906a1f32fa4c32981bbaa26b50f6f89baebd9312dce6862801f8eac8 |
| crates/mu-server/src/devices/api.rs | d5ddebfe8b9b3d3017a38a268f9c09d62fe36f5b | sha256:046ebc0dc3c181e0ceb3bc09a4e2265a71198b289715d664313a62ba84ef0afc |
| crates/mu-server/src/host.rs | 5797fe3d0149abede59e3f0ac7dfe677de4797e0 | sha256:619000f2351a66de39cd554d7d384586548bce3bd467c33cb16d4689d657e551 |
| crates/mu-server/src/images.rs | 8b69ab4d7f167d0707c5d8e58945a0c08e5db22b | sha256:890ce0c80aa91777bcce5cd42d89ecd7c0abe8bfe9a0a5b43f5f252b2a838cca |
| crates/mu-server/src/images/tests.rs | f6bc2d4876d9ad5f63f6f26a5744328d2ab27a58 | sha256:f5ca71634261f16c7d9d15b3b1db4d5eec9c1fe16bc464549a168468286f194c |
| crates/mu-server/src/presence.rs | 8d10f783996f36ff7c9f7de38612cb62c1875b34 | sha256:e62c1ec48e64993f51b16c7ee9366c76718f1afecb6f9310651d5f17ae00f592 |
| crates/mu-server/src/presence/api.rs | a450b3448f4c3726557f64a65b91f91e36437280 | sha256:e529102dda7998435017fee5de0853e5cda5685a4b58f7d421ddb80f58781dc2 |
| crates/mu-server/src/presence/store.rs | e1d01e10965186559ab973f133eb8d8bd762214b | sha256:48f7dcaf77726ada204244be3f1e76389e489272a16df4882169fc69a30899ab |
| crates/mu-server/src/presence/tests.rs | f03774ca5ed1f9c3cd67dab587bbad8cab3d4b95 | sha256:3187a92ec82d9dda481facb20ec53d42c5acd3fac6bf17ac10eff35d89a02992 |
| crates/mu-server/src/serve.rs | ff4f7abff1704f60ce61cd1b30835f1c2edb1c1d | sha256:c041b136ca54ae1a3f886fedef41b01cc4960fd2b10786583252fb7b7add26b5 |
| crates/mu-server/src/service.rs | f8b2a64d8693a56300d84781036646f9f347bfda | sha256:3ec4421de30a83c08b47c9947afe4504c1a8a425e58868a734403013dbffbfec |
| crates/mu-server/src/store.rs | 168821a352ac3de4dbb2afae0a8da517b9acdff4 | sha256:99ba46ba1d142a68438b66f0bd15d8f72ab5a8eb09c726c71dea646d0854dda6 |
| crates/mu-server/src/store/rename.rs | b3436db5740aa13082b19c262c3aea62813b100f | sha256:2a52bc97fb192323aba99795fff6d4447cd43d93b92ef92cc064fb6f38673ef7 |
| crates/mu-server/src/store/worlds.rs | ad662b84703ef431909e8e7756b0ef82583c1ffd | sha256:97dbd3739f493a254b11d8f7e90b7a99890ce67399b441878d29e89889bb5c70 |
| crates/mu-server/tests/devices.rs | f111aba486585a5208c88954e3d419325d4c29b8 | sha256:65a82c74f504d6ad4b8c22cea8fd6103fe5436cc7baaa98043972a12ba1bd34b |
| crates/mu-server/tests/host.rs | ec879b45b7a4fadfeb822d91f6a156b914b4bc41 | sha256:6dcc500d4081c31df46e089a32cb53a290413946519666a205171c20fbcc685f |
| crates/mu-server/tests/live_games.rs | ffb30fd6abcfe46a193d3723607000096ef1ecf6 | sha256:dced1b8a9c6d6ff4b1a8c584862661003326d98dbbcda2020b48e18a11fedea3 |
| crates/mu-server/tests/presence.rs | ea271ac819285db3068a774222ce395eb523753d | sha256:5d68c18cd51be76f26b5ada9241da5e64eaf0f46be9d0ace3cc1b1760065038d |
| crates/mu-server/tests/store.rs | 355eb2d40948665118cc30a0c3825576b69bf28c | sha256:23992f91c5e01d275bae75a1dc4fe9922fde5cee3bea8f648f0baec95a8bc791 |
| crates/mu-server/tests/support/mod.rs | 6690ecafac881567411c44fbd7afa9ab616ff831 | sha256:bd54a4ae108ebdd3554caeb35f1f811de7a42c287e620e70d0378b63b6d23ade |
| docs/src/content/docs/contributing/stored-data.md | 4ba05dcc07e0005bcbefb33bfcd270d729a17b14 | sha256:57a016cd823f60b1ae6f1821255869e4da7a0f3e4653ccf764f6a8189857d8fd |
| docs/src/content/docs/decisions/ids-and-names.md | e59ab68ad90d6df1e9561bdb647a19d19befb6c9 | sha256:0e6f5229fc74672ce0b2cdcdccdcbcae71b4f5e07661d7fa6c0eb81aee23bcc9 |
| docs/src/content/docs/decisions/journal-storage.md | 4d6248ea28436a1486d6d1d48ff184a5f6b2782c | sha256:fa0ec7b12d95d7399793a39f5bb80da141df168f7617ad4b9ee9603f03996517 |
| docs/src/content/docs/decisions/presence.md | 10c840f8b9f3d8e254a9b7c8c7fad2c44f0b5182 | sha256:5bead57fc345cdbe7d716084ea75bb7eba59a1993fa6f6e96dd7ea41816bbdb8 |
| docs/src/content/docs/decisions/telemetry.md | 3064bd4ee5cc2c41fc9f55fdd0fd49d1728840c0 | sha256:16c33b073c18ea2edb53a8fd67b2b3e9de3b81725b0471e5af49f78443865104 |
| docs/src/content/docs/glossary.md | 7c4a9023b01a11ed59b83453bbb6f8e6fab7d683 | sha256:4981373c6c39d696aabef4cbed5fb35e6e9cede3a2d0c73db900385ff2b08289 |
| docs/src/content/docs/guides/configuration.md | 32d0fbd89d089b7ba95f183f398d267925ab3d49 | sha256:69ebeda10253bb1e7ec925faa1c15c04ebabf9523b0b2397559a7a9ee14b134c |
| docs/src/content/docs/guides/devices.md | 079d058bf03554c7a6631b3f7b0a0325f3b49f1e | sha256:726b199e7c0d1b1bd525e2cb799df088fdfb43d8376dbf370734b8487e1800cb |
| docs/src/content/docs/guides/journal-backup.md | 95de41a554a068f733417a218e4e71668f583e6f | sha256:981e3f8f258f8948b7b84f14a976e89c731fbbe3424aa73e0ab4bbd154233c5d |
| docs/src/content/docs/guides/telemetry.md | daf1dcf585bfccdb5cc390b112db88d308068f1d | sha256:f3520680f55e713444ff30011012a2520cf2f860c04d1512bbaeb63a370a50c6 |
| openspec/changes/world-id/.openspec.yaml | 385ccbe5b11441954e5b96676b60624374d1dc5a |  |
| openspec/changes/world-id/clarify.md | 7a5c8bfbfc4bdc2ed68c72b03505186c0de85dd6 |  |
| openspec/changes/world-id/design.md | 746215e625e8e8254604a603ab151e46038257ef |  |
| openspec/changes/world-id/explore.md | 0d58221a9527430c7a27b0dfc2dd1d5452dfa907 |  |
| openspec/changes/world-id/proposal.md | f6683c2b638441fb02cdddcf0e0b3f3a2540def4 |  |
| openspec/changes/world-id/specs/client-connection/spec.md | 2ea10cd1fc9ac6b12bd61d2725507c1a3f8f0091 |  |
| openspec/changes/world-id/specs/client-model/spec.md | 53d1e783b380dfdd56d81fd201bd19197a0382d3 |  |
| openspec/changes/world-id/specs/device-presence/spec.md | 554b74ac199a9fac19410c7cf90d85e5d8d3cddd |  |
| openspec/changes/world-id/specs/event-journal/spec.md | 82534ed65adacd4f04b01bce87da6726a68533fd |  |
| openspec/changes/world-id/specs/ids-and-names/spec.md | c7021268df5f4350bb7b983a20f2106899ee0e44 |  |
| openspec/changes/world-id/specs/lua-scripts/spec.md | 1b4025d2e6ea6686b492055cceb4940f931cfc5b |  |
| openspec/changes/world-id/specs/telemetry/spec.md | d5058191c8ddd78f17c1b1cf59fb04a1d1e8b556 |  |
| openspec/changes/world-id/specs/world-rename/spec.md | dcedf89f749b2345b2ec3b68a32c7b0293a72ef0 |  |
| openspec/changes/world-id/tasks.md | sha256:d2791d05efabee8a6e6d5d04f5d2706c4c8b081df0be1f955e02cbbb805a06e3 |  |
| openspec/review.json | absent |  |

## Plan review (2026-12-27)

Verdict approve at head dd3c81c843b5f7af4bb5096739bb1cd33a7e3924.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
