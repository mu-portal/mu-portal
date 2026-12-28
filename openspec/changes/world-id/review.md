---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-28T00:12:19+00:00
head: e87e26a804d26bf0a2d173173ea196787c93d550
round: 8
next_id: 42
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
| R-40 | verify | blocker | in-change | The span of an AddWorld call that added a world has no mu.world.id if the caller goes away before the answer. Store::add_world finishes the add in a task of its own, but the handler records the id only after it awaits that task. If the 30 s limit of the client ends, or a person stops the verb, during a slow store of the password or a slow read of the secret of an autoconnect, the handler is dropped. Its span then closes with the name alone, and the world is listed. The same late read of the registry also misses the id if another call removes or renames the new world before the handler runs again. | specs/telemetry/spec.md > Requirement: The telemetry of the server names a world by its id too — "The span of a call of `AddWorld` that added a world SHALL carry the id of that world." | Run the add and the record of the id in one task under the span of the call, as restore_journal does with in_current_span, and record done.id, which the store read under its lock. Add a test that drops an AddWorld call after its start and reads the id on its span. If the case is not wanted, state the exception in the requirement and under Not covered of design.md. |  | severity? should-fix 0.70 | unmet-requirement |
| R-41 | verify | blocker | in-change | the requirement 'The telemetry of the server names a world by its id too' is PARTIAL: All six scenarios hold with tests that passed. The code breaks the sentence "The span of a call of `AddWorld` that added a world SHALL carry the id of that world." Input: a client calls AddWorld with a password whose store is slow, and the call ends by its 30 s limit or by a stop of the client. The store still adds and lists the world, as the spec config-store asks for a write whose caller goes away. The handler is dropped before record_id, so its span has mu.world.name and no mu.world.id. ver-1 names the lines. | review > requirement — "The telemetry of the server names a world by its id too" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |

## Repeats

None.

## Accepted

| id | severity | disposition | reason | ticket |
|---|---|---|---|---|
| R-36 | blocker | accepted | The failed run is the known flaky test a_pane_behind_another_one of crates/mu-cli/tests/presence.rs, issue 938. It fails under load on main at 00cd32fa too, this change does not touch that file, and nine other full runs passed. Sean accepted the row on 2026-12-27. |  |
| R-37 | blocker | accepted | The run ended with the exit code 102, because cargo metadata failed before the test ran. The same command passed right after, and the record holds both runs. Sean accepted the row on 2026-12-27. |  |
| R-39 | should-fix | accepted | The gap of design decision D3 is listed in follow-up issue 954. An edit of design.md now forces a full verify pass. |  |

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 055a18fb41b9d3ca85fd8e153688838a9fcba406 | e0f8b961852eb25b3fc36fb4e48a9a1319fd6aee53c6848c118a3340c179ec53 | 4a9f4389e3d3 | changes-requested | 18 | 0 | 0 | 0 |  |
| 2 | plan | check | dd3c81c843b5f7af4bb5096739bb1cd33a7e3924 | 878e4f7eb0ed65ea399bb4de687594262ac650c33154a36af33159078db2c84f | 69cce5613983 | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | fdd6f66486fac4a0eac9943d52b209e1db0b9f21 | 5e61677fdbbb867e09a7a7943984c37c893ff9bf9fc267b307503a9c5ff9533a | 69cce5613983 | changes-requested | 13 | 0 | 0 | 18 |  |
| 4 | implementation | pass | b4dc1de13dbf2c4d436478619799baed090e7776 | be0c2e8fa2139316fccaef201040dd174fa4a8e88cddf4799341884b5f956306 | f3f40ca41c8b | changes-requested | 5 | 0 | 0 | 13 |  |
| 5 | implementation | retry | f022cfa56ca17b82803ee21ac5eb34f9bf2bdda2 | be0c2e8fa2139316fccaef201040dd174fa4a8e88cddf4799341884b5f956306 | f3f40ca41c8b | changes-requested | 1 | 0 | 0 | 4 |  |
| 6 | implementation | retry | c53e5ede8a45ac9d25d12a7598a44727618bef1d | be0c2e8fa2139316fccaef201040dd174fa4a8e88cddf4799341884b5f956306 | f3f40ca41c8b | approve-with-notes | 2 | 0 | 0 | 0 |  |
| 7 | implementation | pass | a73475e082af718ff34ecdf19526144c8020c3c4 | be0c2e8fa2139316fccaef201040dd174fa4a8e88cddf4799341884b5f956306 | f3f40ca41c8b | approve | 0 | 0 | 0 | 1 |  |
| 8 | implementation | pass | e87e26a804d26bf0a2d173173ea196787c93d550 | b02b537a3a38ffee372d654716cfc47a17d3f53379a5ff65dab1755b1c253147 | f3f40ca41c8b | changes-requested | 2 | 0 | 0 | 0 |  |

## Judge

judge: 2 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| The client library makes a span for each call | MET | crates/mu-client/src/telemetry.rs:25 — "span.record("mu.world.name", world);"; crates/mu-client/src/telemetry.rs:68 — "span.record("rpc.connect_rpc.error_code", error.code_name());"; crates/mu-client/src/client.rs:142 — "let span = call_span(spec, world);"; crates/mu-client/src/presence.rs:170 — "let end = self.services.play.report_presence(reports).await;"; crates/mu-cli/tests/client_library.rs:273 — "let fields = ["mu.world.name", "rpc.system", "rpc.service", "rpc.method"]"; crates/mu-cli/tests/client_library.rs:297 — "assert_eq!(failure_of(&span), (true, Some("not_found".to_owned())));"; crates/mu-cli/tests/client_library.rs:319 — "(true, Some("failed_precondition".to_owned()))"; crates/mu-cli/tests/client_library.rs:335 — "(true, Some("deadline_exceeded".to_owned()))"; crates/mu-cli/tests/client_library.rs:258 — "!names.iter().any(\|name\| name.contains("ReportPresence")),"; crates/mu-cli/tests/client_library.rs:372 — "assert_eq!((spans.is_empty(), leaks), (false, Vec::<&String>::new()));" |  | 8 |
| A snapshot gives the id of each world | MET | crates/mu-model/src/state/session.rs:188 — "self.id = Some(listed.id).filter(\|id\| !id.is_empty());"; crates/mu-model/src/state.rs:424 — "id: world.id().map(str::to_owned),"; crates/mu-model/src/server.rs:451 — "self.session.at_mut(index).learn(listed);"; crates/mu-model/tests/snapshot.rs:78 — "Some("01JG3ZK0A1B2C3D4E5F6G7H8J9")"; crates/mu-model/tests/snapshot.rs:90 — "(Some("01JG3ZK0A1B2C3D4E5F6G7H8JA"), Some(ARIA))"; crates/mu-model/tests/snapshot.rs:98 — "assert_eq!(id_of_aria(&rig), None);" |  | 8 |
| The presence file names a world by its id | MET | crates/mu-server/src/presence/store.rs:294 — "params![kind, key, last_used_ms, world.map(\|id\| id.to_string())],"; crates/mu-server/src/presence/store.rs:307 — "let (world, stream) = (world.to_string(), stream.as_str());"; crates/mu-server/tests/presence.rs:713 — "assert_eq!(worlds, [&Some(id.clone())]);"; crates/mu-server/tests/presence.rs:716 — "assert_eq!(worlds, [&id, &id]);"; crates/mu-server/tests/presence.rs:723 — "assert_eq!(names, [""; 0]);" |  | 8 |
| The server moves a presence file of the format 1 | MET | crates/mu-server/src/presence/store.rs:72 — ""UPDATE records SET current_world_id = ?1 WHERE current_world = ?2","; crates/mu-server/src/presence/store.rs:163 — "let migrations = [M::up(FORMAT_1), M::up_with_hook(FORMAT_2, to_ids)];"; crates/mu-server/src/host.rs:463 — ".map(\|world\| Ok((id_of(&world.name)?, world)))"; crates/mu-server/tests/presence.rs:736 — "(Some(ARIA), DESK_USED_MS)"; crates/mu-server/tests/presence.rs:756 — "(Some(ARIA), &id)"; crates/mu-server/tests/presence.rs:779 — "(None, 1_798_034_000_000)"; crates/mu-server/tests/presence.rs:823 — "assert_eq!(state.positions(), ["alpha/bryn main 5"]);" |  | 8 |
| The server copies a presence file before it moves it | MET | crates/mu-identity/src/private_file.rs:297 — "keep_copy(&conn, path, kind, format)?;"; crates/mu-identity/src/private_file.rs:381 — "conn.execute("VACUUM INTO ?1", [target])"; crates/mu-server/tests/presence.rs:844 — "assert_eq!(hosts_of_format_1(&copy), ["attic", "desk"]);"; crates/mu-server/tests/presence.rs:863 — "assert_eq!(fs::read(copy_of(&home)).unwrap(), before);"; crates/mu-server/tests/presence.rs:877 — "matches!(warnings[..], [warning] if warning.contains(&copy)),"; crates/mu-server/tests/presence.rs:899 — "assert_eq!(names, ["journal.db.presence"]);" |  | 8 |
| A value with an id that the journal does not hold goes | MET | crates/mu-server/src/presence.rs:653 — ".filter(\|(world, _, position)\| is_other \|\| position.seq > last \|\| !is_held(*world))"; crates/mu-server/src/presence.rs:667 — "client.current_world = client.current_world.filter(\|world\| is_held(*world));"; crates/mu-server/src/presence.rs:671 — "if record.current_world.is_some_and(\|world\| !is_held(world)) {"; crates/mu-server/src/service.rs:2078 — "presence.follow(portal.journal().as_ref());"; crates/mu-server/tests/presence.rs:978 — "assert_eq!(current_worlds(&rows), [("desk", None)]);"; crates/mu-server/tests/presence.rs:1231 — "[("attic", None), ("den", None), ("desk", Some(new.as_str()))]"; crates/mu-server/tests/presence.rs:1275 — "assert_eq!(current_worlds(&rows(&home)), [("desk", None)]);"; crates/mu-server/tests/presence.rs:1020 — "(None, "")" |  | 8 |
| A renamed world keeps its positions | MET | crates/mu-server/src/presence.rs:344 — "pub(crate) fn rename(&self) {"; crates/mu-server/src/presence.rs:386 — "let held = held_by(journal);"; crates/mu-server/tests/presence.rs:1333 — "assert_eq!(named(&message), [position(ANN, "main", 10)]);"; crates/mu-server/tests/presence.rs:1352 — "assert_eq!(worlds, [("attic", Some(ANN)), ("desk", Some(ANN))]);"; crates/mu-server/tests/presence.rs:1040 — "assert_eq!(rows(&home), before);" |  | 8 |
| Each world of the journal has an id | MET | crates/mu-core/src/journal/file.rs:1517 — ""INSERT INTO worlds (key, name) VALUES (?1, ?2)","; crates/mu-core/src/journal/file.rs:1355 — "let known = inner.worlds.get(&event.world).copied();"; crates/mu-server/src/host.rs:463 — ".map(\|world\| Ok((id_of(&world.name)?, world)))"; crates/mu-cli/tests/journal.rs:995 — "assert_eq!((events, format), (0, 4));"; crates/mu-cli/tests/journal.rs:1030 — "assert_ne!(keys[0].0, keys[1].0);"; crates/mu-cli/tests/journal.rs:1057 — "key_of_event(&path, 1)"; crates/mu-cli/tests/journal.rs:1229 — "assert_eq!(listed_id(&session.server).await, id);"; crates/mu-core/src/journal/file.rs:2261 — "assert_eq!(key_of(&path, 1), id.to_bytes());" |  | 8 |
| Each event of the file is chained by a hash | MET | crates/mu-core/src/journal/file.rs:280 — "hasher.update(key.to_bytes());"; crates/mu-core/src/journal/file.rs:1373 — "let hash = link(&inner.last_hash, &event, key, origin);"; crates/mu-cli/tests/journal.rs:927 — "assert_eq!(stored, computed, "event {count}");"; crates/mu-cli/tests/journal.rs:937 — "assert_eq!(checked_chain(&path), RECORDED);" |  | 8 |
| A journal in memory gives ids | MET | crates/mu-core/src/journal.rs:776 — "fn world_id(&self, world: &WorldName) -> Result<Ulid, JournalError> {"; crates/mu-core/src/journal.rs:702 — "world_id: Some(world_id),"; crates/mu-cli/tests/worlds.rs:1095 — "assert!(is_id(&id), "{id:?}");"; crates/mu-cli/tests/worlds.rs:1096 — "assert_eq!(event.world_id, id);" |  | 8 |
| The server lists a world only with an id | MET | crates/mu-server/src/host.rs:455 — "ids.cell(world).map_err(\|source\| ServeError::WorldId {"; crates/mu-cli/src/server.rs:180 — "let failed = served.as_ref().err().map(\|error\| fail(error));"; crates/mu-server/src/store.rs:1242 — "failure: Some(Notice::new(&name.to_string(), &error.to_string())),"; crates/mu-server/src/store.rs:1606 — "applied.remove(&done.world);"; crates/mu-core/src/portal.rs:250 — ""the world is not listed, because it has no id: {error}""; crates/mu-server/tests/host.rs:733 — "text.contains("alpha/aria") && text.contains("the disk is full"),"; crates/mu-server/tests/store.rs:2153 — "assert_eq!(added.change, None);"; crates/mu-server/tests/store.rs:2196 — "assert_eq!(portal.ids().get(&aria).unwrap().to_string().len(), 26);"; crates/mu-core/tests/portal.rs:1136 — "assert!(errors[0].contains("beta/bryn"), "{logs}");" |  | 8 |
| A restore gives each world the id of the backup | MET | crates/mu-server/src/service.rs:2077 — "portal.refresh_ids().await;"; crates/mu-core/src/world_ids.rs:160 — "cell.set(id);"; crates/mu-core/src/portal.rs:514 — "self.router.changed();"; crates/mu-cli/tests/journal_backup.rs:474 — "assert_eq!(after[WORLD], key);"; crates/mu-cli/tests/journal_backup.rs:477 — "assert_ne!(after[BRYN], before[BRYN]);"; crates/mu-cli/tests/journal_backup.rs:497 — "assert_eq!(ids(&client).await[WORLD], key);"; crates/mu-cli/tests/journal_backup.rs:516 — "assert!(changes().await > start);" |  | 8 |
| A world has an id from the system | MET | crates/mu-core/src/journal/file.rs:1517 — ""INSERT INTO worlds (key, name) VALUES (?1, ?2)","; crates/mu-core/src/journal/file.rs:1490 — ""UPDATE worlds SET name = ?1 WHERE key = ?2","; crates/mu-core/src/world_ids.rs:83 — "let id = self.journal.world_id(world)?;"; crates/mu-cli/tests/worlds.rs:948 — "assert!(is_id(&id), "{id:?}");"; crates/mu-cli/tests/worlds.rs:960 — "assert_ne!(aria, bryn);"; crates/mu-cli/tests/worlds.rs:974 — "assert_eq!(id_of(&second.client(), "alpha/aria").await, id);"; crates/mu-cli/tests/world_rename.rs:209 — "assert_eq!(id_of("alpha/ann").await, id);"; crates/mu-cli/tests/worlds.rs:992 — "assert_eq!(id_of(&client, "alpha/bryn").await, id);" |  | 8 |
| The API gives the id of a world beside its name | MET | crates/mu-server/src/convert.rs:107 — "id: world_id(id),"; crates/mu-server/src/convert.rs:144 — "world_id: world_id(event.world_id),"; crates/mu-server/src/service.rs:633 — "world_id: convert::world_id(id),"; crates/mu-server/src/presence/api.rs:185 — "current_world_id: convert::world_id(world.map(\|world\| world.id)),"; crates/mu-server/src/presence/api.rs:195 — "world_id: convert::world_id(Some(world.id)),"; crates/mu-server/src/devices/api.rs:239 — "current_world_id: convert::world_id(record.current_world.as_ref().map(\|world\| world.id)),"; crates/mu-server/src/backup.rs:63 — ".map_or_else(Vec::new, \|id\| id.to_bytes().to_vec()),"; crates/mu-cli/tests/worlds.rs:1010 — "assert_eq!((event.world.as_str(), &event.world_id), ("alpha/aria", &id));"; crates/mu-cli/tests/worlds.rs:1024 — "(change.world.as_str(), &change.world_id),"; crates/mu-server/tests/presence.rs:923 — "assert_eq!(message.positions, [seen]);"; crates/mu-server/tests/presence.rs:933 — "assert_eq!(worlds, [(Some(ARIA), &id)]);"; crates/mu-server/tests/presence.rs:952 — "(None, "")"; crates/mu-cli/tests/journal_backup.rs:438 — "(Some(WORLD), Some(id.as_str()))" |  | 8 |
| A message keeps the id of a world that left the list | MET | crates/mu-server/src/store/worlds.rs:321 — "let id = portal.ids().held(&name);"; crates/mu-server/src/store.rs:1602 — "let before = if leaves { ids.held(edit.name()) } else { None };"; crates/mu-core/src/journal/file.rs:524 — "world_id: key"; crates/mu-cli/tests/worlds.rs:1046 — "(change.world.as_str(), &change.world_id),"; crates/mu-cli/tests/worlds.rs:1057 — "(event.world.as_str(), event.text.as_str(), &event.world_id),"; crates/mu-cli/tests/worlds.rs:1081 — "assert_eq!(changes, [("alpha/aria", id.as_str(), removed)]);"; crates/mu-server/src/service.rs:2535 — "assert_eq!(found, [("beta/bryn", id.to_string().as_str())]);" |  | 8 |
| mu world list prints the id on request | MET | crates/mu-cli/src/world.rs:168 — "crate::remote::call(&server, \|client\| async move { client.list_worlds().await })?;"; crates/mu-cli/src/world.rs:169 — "worlds.sort_by(\|a, b\| a.name.cmp(&b.name));"; crates/mu-cli/src/world.rs:201 — ""state": state.name(),"; crates/mu-cli/tests/worlds.rs:1102 — "#[serde(deny_unknown_fields)]"; crates/mu-cli/tests/worlds.rs:1157 — "assert_eq!(entry.id, id_of(&client, &entry.name).await);"; crates/mu-cli/tests/worlds.rs:1173 — "assert_eq!(shown, [("alpha/aria", "connected")]);"; crates/mu-cli/tests/worlds.rs:1182 — "assert_eq!(stderr(&output).lines().count(), 1, "{}", stderr(&output));" |  | 8 |
| mu world list with no flag prints no id | MET | crates/mu-cli/src/world.rs:217 — "WorldCommand::List { config, .. } => match config.worlds("world") {"; crates/mu-cli/tests/worlds.rs:1197 — "assert_eq!(stdout(&output), "alpha/aria\\n");"; crates/mu-cli/tests/worlds.rs:1199 — "assert_eq!(call, Err(std::io::ErrorKind::WouldBlock));" |  | 8 |
| The key id of mu.world holds the id of the world | MET | crates/mu-core/src/lua.rs:933 — "world_table.set("id", world_tables.id.to_string())?;"; crates/mu-core/src/lua.rs:481 — "self.write_id();"; crates/mu-core/src/lua.rs:556 — "is_written &= table.raw_set("id", id.to_string()).is_ok();"; crates/mu-cli/src/world.rs:519 — "LuaHost::load(world, &mu_core::IdCell::fixed(mu_core::Ulid::nil()))"; crates/mu-cli/tests/worlds.rs:1216 — "assert_eq!(lines, [id]);"; crates/mu-cli/tests/journal_backup.rs:540 — "assert_eq!(support::lines_at(&game, 1).await, [key]);"; crates/mu-core/src/lua.rs:1659 — "assert_eq!(send(&host, "x").0, change(&format!("{second} true")));"; crates/mu-cli/tests/world_input.rs:226 — "assert_eq!(clean(&input(&config, &["x"])), NO_ID);" |  | 8 |
| A script knows its world and the origin of a line | MET | crates/mu-core/src/lua.rs:932 — "world_table.set("name", world.name.as_str())?;"; crates/mu-core/src/lua.rs:937 — "world_table.set("login", world.login.as_ref().map(crate::world::Login::name))?;"; crates/mu-core/src/lua.rs:174 — "Self::Input(line) => function.call::<Value>((text, line.origin.name())),"; crates/mu-cli/tests/world_input.rs:210 — "assert_eq!(text, "alpha/aria\|alpha\|aria\|pennmush,tinymux\|Aria\\n");"; crates/mu-cli/tests/world_input.rs:220 — "assert_eq!(text, format!("{}\|alpha/aria\\n", NO_ID.trim_end()));"; crates/mu-cli/tests/world_input.rs:232 — "assert_eq!(clean(&input(&config, &["x"])), "nil\\n");"; crates/mu-cli/tests/world_input.rs:244 — "assert_eq!(clean(&output), "character,game,id,login,name,types\\n");"; crates/mu-cli/tests/world_input.rs:251 — ""player\\n""; crates/mu-core/tests/scripts.rs:1192 — "assert_eq!(game.wait_for_lines(2).await[1], "script");" |  | 8 |
| The telemetry of the server names a world by its id too | PARTIAL | crates/mu-server/src/service.rs:1727 — "record_id(self.portal.ids(), &world);"; crates/mu-core/src/session.rs:1301 — "state_gauge(self.world(), self.gauge_id, state, 0);"; crates/mu-cli/tests/telemetry.rs:1140 — "assert_eq!(attribute(&span, "mu.world.id"), Some(id));"; crates/mu-cli/tests/telemetry_engine.rs:756 — "assert_eq!((disconnected(old), disconnected(new)), (Some(0), Some(1)));" | All six scenarios hold with tests that passed. The code breaks the sentence "The span of a call of `AddWorld` that added a world SHALL carry the id of that world." Input: a client calls AddWorld with a password whose store is slow, and the call ends by its 30 s limit or by a stop of the client. The store still adds and lists the world, as the spec config-store asks for a write whose caller goes away. The handler is dropped before record_id, so its span has mu.world.name and no mu.world.id. ver-1 names the lines. | 8 |
| A span for each API call | MET | crates/mu-server/src/service.rs:982 — "Span::current().record("mu.world.name", tracing::field::display(world));"; crates/mu-server/src/service.rs:727 — "span.record("rpc.connect_rpc.error_code", error.code.as_str());"; crates/mu-cli/tests/telemetry.rs:985 — "attribute(&span, "mu.world.name").as_deref(),"; crates/mu-cli/tests/telemetry.rs:1040 — "subscribe.end_time_unix_nano <= send.start_time_unix_nano,"; crates/mu-cli/tests/telemetry.rs:1064 — "Some("not_found")" |  | 8 |
| A span for each command of a world | MET | crates/mu-core/src/session.rs:1276 — "mu.world.name = %self.parts.world,"; crates/mu-core/src/session.rs:1285 — "command.record("otel.status_code", "ERROR");"; crates/mu-cli/tests/telemetry.rs:1214 — "assert_eq!(command.parent_span_id, call.span_id);"; crates/mu-cli/tests/telemetry.rs:1228 — "Some("system")"; crates/mu-cli/tests/telemetry.rs:1274 — "assert!(is_error(&sends[0]), "{:?}", sends[0]);" |  | 8 |
| A span for each connection of a world | MET | crates/mu-core/src/session.rs:1665 — "mu.world.name = %self.parts.world,"; crates/mu-core/src/session.rs:281 — "span.record("mu.connection.end", cause.end());"; crates/mu-cli/tests/telemetry.rs:1243 — "Some("stopped")"; crates/mu-cli/tests/telemetry.rs:1297 — "Some("connect_failed")"; crates/mu-cli/tests/telemetry.rs:1320 — "assert!(!is_error(&span), "{span:?}");"; crates/mu-cli/tests/telemetry_engine.rs:902 — "assert_eq!(end.as_deref(), Some("lost"));"; crates/mu-cli/tests/telemetry_engine.rs:991 — "assert_eq!(end.as_deref(), Some("journal"));" |  | 8 |
| Metrics of the journal | MET | crates/mu-core/src/session.rs:1036 — ""monotonic_counter.mu.journal.events" = 1_u64,"; crates/mu-server/src/service.rs:293 — ""histogram.mu.subscriber.lag" = lag,"; crates/mu-server/src/service.rs:307 — ""monotonic_counter.mu.subscriber.lagged" = 1_u64,"; crates/mu-cli/tests/telemetry.rs:1332 — "assert_eq!(inputs, Some(2.0));"; crates/mu-cli/tests/telemetry.rs:1346 — "assert!(count >= 3, "{count}");"; crates/mu-cli/tests/telemetry_engine.rs:429 — "assert_eq!(memory.value("mu.subscriber.lagged", &[]), Some(1));" |  | 8 |
| Metrics of the worlds | MET | crates/mu-core/src/session.rs:1239 — ""monotonic_counter.mu.commands.dropped" = 1_u64,"; crates/mu-core/src/session.rs:1055 — ""monotonic_counter.mu.script.errors" = 1_u64,"; crates/mu-core/src/session.rs:1839 — ""monotonic_counter.mu.keepalive.sent" = 1_u64,"; crates/mu-core/src/session.rs:1891 — ""monotonic_counter.mu.anti_idle.sent" = 1_u64,"; crates/mu-cli/tests/telemetry_engine.rs:502 — "memory.value("mu.commands.dropped", &[world, ("mu.drop.reason", "depth")]),"; crates/mu-cli/tests/telemetry_engine.rs:529 — "Some(5)"; crates/mu-cli/tests/telemetry_engine.rs:705 — "memory.value("mu.commands.dropped", &[("mu.world.name", "alpha/aria")]),"; crates/mu-cli/tests/telemetry_engine.rs:786 — "memory.value("mu.keepalive.sent", &[("mu.world.name", "alpha/aria")]),"; crates/mu-cli/tests/telemetry_engine.rs:812 — "(Some(2), None)" |  | 8 |
| The gauge of the world state | MET | crates/mu-core/src/session.rs:699 — "state_gauge(&session.parts.world, session.gauge_id, start, 1);"; crates/mu-core/src/session.rs:1262 — "state_gauge(self.world(), self.gauge_id, old.state, 0);"; crates/mu-cli/tests/telemetry.rs:1361 — "assert_eq!(world_state(&collector, "disconnected"), Some(1.0));"; crates/mu-cli/tests/telemetry.rs:1369 — "assert_eq!(world_state(&collector, "connected"), Some(0.0));"; crates/mu-cli/tests/telemetry_engine.rs:876 — "(state("reconnecting"), state("connected"))," |  | 8 |
| Metrics of a failing journal | MET | crates/mu-core/src/session.rs:1005 — ""monotonic_counter.mu.journal.failures" = 1_u64,"; crates/mu-core/src/session.rs:1016 — ""monotonic_counter.mu.journal.halts" = 1_u64,"; crates/mu-cli/tests/telemetry_engine.rs:1008 — "assert_eq!(memory.value("mu.journal.failures", &[world]), Some(2));"; crates/mu-cli/tests/telemetry_engine.rs:1024 — "assert_eq!(memory.value("mu.journal.failures", &[world]), Some(10));" |  | 8 |
| A span and a metric for each fetch of a picture | MET | crates/mu-server/src/images.rs:484 — "mu.world.name = %world,"; crates/mu-server/src/images.rs:514 — ""monotonic_counter.mu.image.fetches" = 1_u64,"; crates/mu-server/src/images/tests.rs:1464 — "spans[0].contains("image.fetch{mu.world.name=alpha/aria mu.image.result=\\"ok\\"}"),"; crates/mu-server/src/images/tests.rs:1484 — "spans[0].contains("mu.image.result=\\"blocked\\" otel.status_code=\\"ERROR\\""),"; crates/mu-server/src/images/tests.rs:1498 — "assert_eq!((spans.len(), counts.len()), (1, 1));" |  | 8 |
| The span of a search carries its counts | MET | crates/mu-server/src/service.rs:1331 — "span.record("mu.search.examined", count(page.examined));"; crates/mu-server/src/service.rs:1333 — "span.record("mu.search.indexed", page.indexed);"; crates/mu-cli/tests/telemetry.rs:1463 — "(Some(Value::IntValue(1)), Some(Value::BoolValue(true)))"; crates/mu-cli/tests/telemetry.rs:1477 — "Some(Value::BoolValue(false))"; crates/mu-cli/tests/telemetry.rs:1501 — "stays_out(&collector, &run, "marker-9c2e");" |  | 8 |
| The metric of the dropped prompts | MET | crates/mu-core/src/session.rs:1251 — ""monotonic_counter.mu.prompts.dropped" = 1_u64,"; crates/mu-core/src/session.rs:2135 — "Inbound::Prompt(prompt) if !has_visible_text(&prompt) => self.dropped_prompt(),"; crates/mu-cli/tests/telemetry_engine.rs:847 — "(Some(2), Some(1))"; crates/mu-cli/tests/telemetry_engine.rs:853 — "assert_eq!(prompts_of(&["HP 10> "]), (None, Some(1)));" |  | 8 |
| A call that the server refuses for its scope leaves a span and a warning | MET | crates/mu-server/src/access.rs:249 — "failed(&span, &error);"; crates/mu-server/src/access.rs:256 — "the server refused a call for its scope: service {service}, method {method}, listener {}, scope {}{device}{end}"; crates/mu-server/src/access/tests.rs:417 — "r#"rpc.connect_rpc.error_code="permission_denied""#,"; crates/mu-server/src/access/tests.rs:446 — "assert!(!spans[0].contains("mu.world"), "{}", spans[0]);"; crates/mu-server/src/access/tests.rs:460 — "assert_eq!(logs.with("WARN"), Vec::<String>::new());" |  | 8 |
| The telemetry holds no presence | MET | crates/mu-server/src/presence/api.rs:48 — "let first = traced(ctx, async {"; crates/mu-server/src/service.rs:706 — "mu.device = caller.and_then(Caller::device),"; crates/mu-server/src/presence.rs:466 — ""monotonic_counter.mu.presence.reports" = 1_u64,"; crates/mu-server/src/presence/store.rs:171 — ""the presence file {} moved from the format {from} to the format {FORMAT}, and {} \\"; crates/mu-cli/tests/telemetry.rs:1764 — "assert_eq!(attribute(&report, "mu.world.name"), None);"; crates/mu-cli/tests/telemetry.rs:1768 — "assert!(!has_word(&export, word), "the export holds {word}");"; crates/mu-server/tests/presence.rs:1418 — "assert!(!words.any(\|word\| word == "4711"), "{text}");" |  | 8 |
| A rename refuses a name that the journal knows | MET | crates/mu-server/src/store/rename.rs:316 — "{new}: the journal holds the history of an earlier world with this name, so"; crates/mu-core/src/journal/file.rs:1475 — "return Err(JournalError::WorldHasEvents(new.clone()));"; crates/mu-core/src/journal/file.rs:1482 — "DELETE FROM worlds WHERE key = ?1"; crates/mu-core/src/journal/file.rs:1490 — "UPDATE worlds SET name = ?1 WHERE key = ?2"; crates/mu-core/src/journal.rs:769 — "inner.worlds.remove(new);"; crates/mu-cli/tests/world_rename.rs:932 — "assert!(exists(dir.path(), "characters/alpha/aria.toml"));"; crates/mu-cli/tests/world_rename.rs:959 — "json!([{ "name": "alpha/bryn", "id": id, "state": "disconnected" }])"; crates/mu-core/src/journal/contract.rs:406 — "assert_eq!(journal.worlds().unwrap(), [(id, bryn.clone())].into());" |  | 8 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| The span of a send | crates/mu-cli/tests/client_library.rs: a_send_makes_a_client_span | covered | pass | 8 |
| The span of a refused call | crates/mu-cli/tests/client_library.rs: a_refused_call_marks_its_span | covered | pass | 8 |
| The span of a refused stream | crates/mu-cli/tests/client_library.rs: a_refused_stream_marks_its_span | covered | pass | 8 |
| The span of a call with no answer | crates/mu-cli/tests/client_library.rs: a_call_with_no_answer_marks_its_span | covered | pass | 8 |
| A report of the presence makes no client span | crates/mu-cli/tests/client_library.rs: a_report_of_the_presence_makes_no_client_span | covered | pass | 8 |
| No text in a field | crates/mu-cli/tests/client_library.rs: a_span_holds_no_text | covered | pass | 8 |
| The id of a world | crates/mu-model/tests/snapshot.rs: the_id_of_a_world | covered | pass | 8 |
| A new list gives another id | crates/mu-model/tests/snapshot.rs: a_new_list_gives_another_id | covered | pass | 8 |
| A server that gives no id | crates/mu-model/tests/snapshot.rs: a_server_that_gives_no_id | covered | pass | 8 |
| The rows of a report | crates/mu-server/tests/presence.rs: the_rows_of_a_report | covered | pass | 8 |
| The records and the positions of the format 1 | crates/mu-server/tests/presence.rs: the_records_and_the_positions_of_the_format_1 | covered | pass | 8 |
| A current world with no event | crates/mu-server/tests/presence.rs: a_current_world_with_no_event | covered | pass | 8 |
| A name that the journal does not hold | crates/mu-server/tests/presence.rs: a_name_that_the_journal_does_not_hold | covered | pass | 8 |
| A removed world that the journal holds | crates/mu-server/tests/presence.rs: a_removed_world_that_the_journal_holds | covered | pass | 8 |
| The copy of the format 1 | crates/mu-server/tests/presence.rs: the_copy_of_the_format_1 | covered | pass | 8 |
| A copy from an earlier start | crates/mu-server/tests/presence.rs: a_copy_from_an_earlier_start | covered | pass | 8 |
| A path that the server cannot write | crates/mu-server/tests/presence.rs: a_path_that_the_server_cannot_write | covered | pass | 8 |
| A file of the current format | crates/mu-server/tests/presence.rs: a_file_of_the_current_format | covered | pass | 8 |
| A current world that another journal does not hold | crates/mu-server/tests/presence.rs: a_current_world_that_another_journal_does_not_hold | covered | pass | 8 |
| A current world after a restore | crates/mu-server/tests/presence.rs: a_current_world_after_a_restore | covered | pass | 8 |
| Two clients of a device after a restore | crates/mu-server/tests/presence.rs: two_clients_of_a_device_after_a_restore | covered | pass | 8 |
| A rename that takes the name of a removed world | crates/mu-server/tests/presence.rs: a_rename_that_takes_the_name_of_a_removed_world | covered | pass | 8 |
| A rename | crates/mu-server/tests/presence.rs: a_renamed_world_keeps_its_positions | covered | pass | 8 |
| The current world of two devices | crates/mu-server/tests/presence.rs: a_renamed_world_is_still_the_current_one | covered | pass | 8 |
| The file at a rename | crates/mu-server/tests/presence.rs: the_file_at_a_rename | covered | pass | 8 |
| The keys of two worlds | crates/mu-cli/tests/journal.rs: the_keys_of_two_worlds | covered | pass | 8 |
| A key outlives a restart | crates/mu-cli/tests/journal.rs: a_key_outlives_a_restart | covered | pass | 8 |
| A loaded world with no event | crates/mu-cli/tests/journal.rs: a_loaded_world_with_no_event | covered | pass | 8 |
| The first event stores the id of the load | crates/mu-core/src/journal/file.rs: the_id_outlives_a_close_of_the_file | covered | pass | 8 |
| A journal file of an older build | crates/mu-cli/tests/journal.rs: a_journal_file_of_an_older_build | covered | pass | 8 |
| A test recomputes the chain | crates/mu-cli/tests/journal.rs: a_test_recomputes_the_chain | covered | pass | 8 |
| A world of a server with no journal file | crates/mu-cli/tests/worlds.rs: a_world_of_a_server_with_no_journal_file | covered | pass | 8 |
| A journal that fails at the start | crates/mu-server/tests/host.rs: a_journal_that_fails_at_the_start | covered | pass | 8 |
| A journal that fails at an add | crates/mu-server/tests/store.rs: a_journal_that_fails_at_an_add | covered | pass | 8 |
| A journal that works again | crates/mu-server/tests/store.rs: a_journal_that_works_again | covered | pass | 8 |
| One world of two with no id | crates/mu-core/tests/portal.rs: one_world_of_two_with_no_id | covered | pass | 8 |
| A world of the backup | crates/mu-cli/tests/journal_backup.rs: a_world_of_the_backup | covered | pass | 8 |
| A client that reads the list | crates/mu-cli/tests/journal_backup.rs: a_client_that_reads_the_list | covered | pass | 8 |
| A restore with no loaded world | crates/mu-cli/tests/journal_backup.rs: a_restore_with_no_loaded_world | covered | pass | 8 |
| A world with no event has an id | crates/mu-cli/tests/worlds.rs: a_world_with_no_event_has_an_id | covered | pass | 8 |
| Two worlds | crates/mu-cli/tests/worlds.rs: two_worlds_have_two_ids | covered | pass | 8 |
| The id outlives a restart | crates/mu-cli/tests/worlds.rs: the_id_outlives_a_restart | covered | pass | 8 |
| The id outlives a rename | crates/mu-cli/tests/world_rename.rs: the_id_outlives_a_rename | covered | pass | 8 |
| A world that is removed and added again | crates/mu-cli/tests/worlds.rs: a_world_that_is_removed_and_added_again | covered | pass | 8 |
| The id of an event | crates/mu-cli/tests/worlds.rs: the_id_of_an_event | covered | pass | 8 |
| The id of an added world | crates/mu-cli/tests/worlds.rs: the_id_of_an_added_world | covered | pass | 8 |
| The id of the current world of a device | crates/mu-server/tests/presence.rs: the_id_of_the_current_world_of_a_device | covered | pass | 8 |
| A record with no current world | crates/mu-server/tests/presence.rs: a_record_with_no_current_world | covered | pass | 8 |
| The id in a line of a backup | crates/mu-cli/tests/journal_backup.rs: the_id_in_a_line_of_a_backup | covered | pass | 8 |
| The id of a removed world | crates/mu-cli/tests/worlds.rs: the_id_of_a_removed_world | covered | pass | 8 |
| The id of a world that a reload removes | crates/mu-cli/tests/worlds.rs: the_id_of_a_world_that_a_reload_removes | covered | pass | 8 |
| The list as JSON | crates/mu-cli/tests/worlds.rs: the_list_as_json | covered | pass | 8 |
| The state of a connected world | crates/mu-cli/tests/worlds.rs: the_state_of_a_connected_world | covered | pass | 8 |
| No server | crates/mu-cli/tests/worlds.rs: the_list_as_json_with_no_server | covered | pass | 8 |
| The list with no flag | crates/mu-cli/tests/worlds.rs: the_list_with_no_flag | covered | pass | 8 |
| The id of the world in a script of the server | crates/mu-cli/tests/worlds.rs: the_id_of_the_world_in_a_script_of_the_server | covered | pass | 8 |
| The id of the world after a restore | crates/mu-cli/tests/journal_backup.rs: the_id_of_the_world_after_a_restore | covered | pass | 8 |
| A frozen table follows the cell | crates/mu-core/src/lua.rs: a_frozen_table_follows_the_cell | covered | pass | 8 |
| A verb with no server | crates/mu-cli/tests/world_input.rs: a_verb_with_no_server | covered | pass | 8 |
| The fields of the world | crates/mu-cli/tests/world_input.rs: the_fields_of_the_world | covered | pass | 8 |
| The old key of the name of the world | crates/mu-cli/tests/world_input.rs: the_old_key_of_the_name_of_the_world | covered | pass | 8 |
| A world with no login | crates/mu-cli/tests/world_input.rs: a_world_with_no_login | covered | pass | 8 |
| The keys of the world table | crates/mu-cli/tests/world_input.rs: the_keys_of_the_world_table | covered | pass | 8 |
| The origin of a line from a client | crates/mu-cli/tests/world_input.rs: the_origin_of_a_line_from_a_client | covered | pass | 8 |
| The origin of a line from a handler | crates/mu-core/tests/scripts.rs: a_script_sees_the_origin_of_a_handler_line | covered | pass | 8 |
| The id on the span of a send | crates/mu-cli/tests/telemetry.rs: the_id_on_the_span_of_a_send | covered | pass | 8 |
| The id on the span of a command and of a connection | crates/mu-cli/tests/telemetry.rs: the_id_on_the_span_of_a_command_and_of_a_connection | covered | pass | 8 |
| The id on a metric of the journal | crates/mu-cli/tests/telemetry.rs: the_id_on_a_metric_of_the_journal | covered | pass | 8 |
| The gauge after a restore | crates/mu-cli/tests/telemetry_engine.rs: the_gauge_after_a_restore | covered | pass | 8 |
| The id on the span of an add | crates/mu-cli/tests/telemetry.rs: the_id_on_the_span_of_an_add | covered | pass | 8 |
| A call for an unknown world | crates/mu-cli/tests/telemetry.rs: a_call_for_an_unknown_world | covered | pass | 8 |
| The span of a Send | crates/mu-cli/tests/telemetry.rs: span_of_a_send | covered | pass | 8 |
| The span of a Subscribe | crates/mu-cli/tests/telemetry.rs: span_of_a_subscribe | covered | pass | 8 |
| A failed call | crates/mu-cli/tests/telemetry.rs: span_of_a_failed_call | covered | pass | 8 |
| A command under its call | crates/mu-cli/tests/telemetry.rs: command_under_its_call | covered | pass | 8 |
| A command of the server | crates/mu-cli/tests/telemetry.rs: command_of_the_server | covered | pass | 8 |
| A command that fails | crates/mu-cli/tests/telemetry.rs: failed_command_span_is_error | covered | pass | 8 |
| The connection of a fake world | crates/mu-cli/tests/telemetry.rs: connection_of_a_fake_world | covered | pass | 8 |
| A connect that fails | crates/mu-cli/tests/telemetry.rs: failed_connect_span_is_error | covered | pass | 8 |
| The game closes the connection | crates/mu-cli/tests/telemetry.rs: closed_connection_span_is_not_error | covered | pass | 8 |
| A connection that is lost | crates/mu-cli/tests/telemetry_engine.rs: lost_connection_span_is_error | covered | pass | 8 |
| A connection that the journal ends | crates/mu-cli/tests/telemetry_engine.rs: journal_halt_span_is_error | covered | pass | 8 |
| The events of a world | crates/mu-cli/tests/telemetry.rs: events_of_a_world | covered | pass | 8 |
| The lag of a subscriber | crates/mu-cli/tests/telemetry.rs: lag_of_a_subscriber | covered | pass | 8 |
| A stream that a lag ended | crates/mu-cli/tests/telemetry_engine.rs: lagged_stream_is_counted | covered | pass | 8 |
| A command past the depth limit | crates/mu-cli/tests/telemetry_engine.rs: command_past_the_depth_limit | covered | pass | 8 |
| A command over the rate | crates/mu-cli/tests/telemetry_engine.rs: command_over_the_rate | covered | pass | 8 |
| Commands at the rate | crates/mu-cli/tests/telemetry_engine.rs: commands_at_the_rate | covered | pass | 8 |
| The keepalive lines | crates/mu-cli/tests/telemetry_engine.rs: keepalive_lines_are_counted | covered | pass | 8 |
| The anti-idle lines | crates/mu-cli/tests/telemetry_engine.rs: anti_idle_lines_are_counted | covered | pass | 8 |
| A world that never connects | crates/mu-cli/tests/telemetry.rs: world_that_never_connects | covered | pass | 8 |
| The state at the stop | crates/mu-cli/tests/telemetry.rs: state_at_the_stop | covered | pass | 8 |
| A world that waits to reconnect | crates/mu-cli/tests/telemetry_engine.rs: gauge_shows_reconnecting | covered | pass | 8 |
| Failed tries of an append | crates/mu-cli/tests/telemetry_engine.rs: failed_tries_are_counted | covered | pass | 8 |
| A world that the journal halted | crates/mu-cli/tests/telemetry_engine.rs: a_halted_world_is_counted | covered | pass | 8 |
| A fetch | crates/mu-server/src/images/tests.rs: a_fetch_has_a_span_and_a_count | covered | pass | 8 |
| A refused address | crates/mu-server/src/images/tests.rs: a_refused_address_marks_the_span | covered | pass | 8 |
| A kept picture | crates/mu-server/src/images/tests.rs: a_kept_picture_has_no_span | covered | pass | 8 |
| The span of a search | crates/mu-cli/tests/telemetry.rs: the_span_of_a_search | covered | pass | 8 |
| A search with a short word | crates/mu-cli/tests/telemetry.rs: a_search_with_a_short_word | covered | pass | 8 |
| Two keepalives and one prompt | crates/mu-cli/tests/telemetry_engine.rs: dropped_prompts_are_counted | covered | pass | 8 |
| A world with no keepalive | crates/mu-cli/tests/telemetry_engine.rs: a_world_with_no_keepalive_counts_no_dropped_prompt | covered | pass | 8 |
| The span of a refused call | crates/mu-server/src/access/tests.rs: a_refused_call_leaves_a_span | covered | pass | 8 |
| The warning of a refused call | crates/mu-server/src/access/tests.rs: the_warning_of_a_refusal_holds_no_text | covered | pass | 8 |
| An allowed call writes no warning | crates/mu-server/src/access/tests.rs: an_allowed_call_writes_no_warning | covered | pass | 8 |
| A report in the export | crates/mu-cli/tests/telemetry.rs: a_report_leaves_no_trace_in_the_export | covered | pass | 8 |
| The history of a removed world | crates/mu-cli/tests/world_rename.rs: the_history_of_a_removed_world_is_refused | covered | pass | 8 |
| The name of a removed world with no event | crates/mu-cli/tests/world_rename.rs: the_name_of_a_removed_world_with_no_event | covered | pass | 8 |

### Not run

None.

## Verification runs

- exit 0: `git merge-base --is-ancestor origin/main HEAD` (round 8)
- exit 0: `test -s crates/mu-cli/tests/fixtures/journal-format-4.db.hex` (round 8)
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(id) | test(journal)'` (round 8)
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(rename)'` (round 8)
- exit 0: `cargo nextest run -p mu-core -p mu-proto -p mu-server -p mu-cli --locked -E 'test(backup) | test(journal) | test(number)'` (round 8)
- exit 0: `cargo nextest run -p mu-core --locked -E 'test(cell) | test(refresh) | test(journal) | test(world)'` (round 8)
- exit 0: `cargo nextest run -p mu-server --locked --test host --test store` (round 8)
- exit 0: `cargo nextest run -p mu-cli --locked --test worlds --test world_rename --test journal --test journal_backup` (round 8)
- exit 0: `cargo nextest run -p mu-model -p mu-tui --locked` (round 8)
- exit 0: `cargo nextest run -p mu-identity -p mu-config -p mu-core --locked -E 'test(copy) | test(part) | test(format) | test(migrat)'` (round 8)
- exit 0: `cargo nextest run -p mu-server --locked --test presence` (round 8)
- exit 0: `cargo nextest run -p mu-cli --locked --test worlds --test world_rename` (round 8)
- exit 0: `cargo nextest run -p mu-core -p mu-cli --locked -E 'test(world) | test(lua) | test(origin) | test(server)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --locked --test telemetry --test telemetry_engine --test client_library && cargo nextest run -p mu-server -p mu-core -p mu-client --locked` (round 8)
- exit 0: `cargo nextest run -p mu-cli --locked --test journal_backup --test telemetry_engine && cargo nextest run -p mu-server --locked --test presence` (round 8)
- exit 0: `mise run lint:changes` (round 8)
- exit 0: `cargo clippy --workspace --all-targets --locked -- -D warnings` (round 8)
- exit 0: `mise run check && mise run docs:check` (round 8)
- exit 0: `cargo nextest run -p mu-core -p mu-cli -p mu-server --locked -E 'test(world_ids) | test(follows_the_cell) | test(removed_world) | test(reload_removes) | test(no_loaded_world) | test(span_of_an_add) | test(makes_no_client_span) | test(another_journal_does_not_hold) | test(after_a_restore)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test client_library --locked -E 'test(=a_send_makes_a_client_span)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test client_library --locked -E 'test(=a_refused_call_marks_its_span)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test client_library --locked -E 'test(=a_refused_stream_marks_its_span)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test client_library --locked -E 'test(=a_call_with_no_answer_marks_its_span)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test client_library --locked -E 'test(=a_report_of_the_presence_makes_no_client_span)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test client_library --locked -E 'test(=a_span_holds_no_text)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test snapshot --locked -E 'test(=the_id_of_a_world)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test snapshot --locked -E 'test(=a_new_list_gives_another_id)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test snapshot --locked -E 'test(=a_server_that_gives_no_id)'` (round 8)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=the_rows_of_a_report)'` (round 8)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=the_records_and_the_positions_of_the_format_1)'` (round 8)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=a_current_world_with_no_event)'` (round 8)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=a_name_that_the_journal_does_not_hold)'` (round 8)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=a_removed_world_that_the_journal_holds)'` (round 8)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=the_copy_of_the_format_1)'` (round 8)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=a_copy_from_an_earlier_start)'` (round 8)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=a_path_that_the_server_cannot_write)'` (round 8)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=a_file_of_the_current_format)'` (round 8)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=a_current_world_that_another_journal_does_not_hold)'` (round 8)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=a_current_world_after_a_restore)'` (round 8)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=two_clients_of_a_device_after_a_restore)'` (round 8)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=a_rename_that_takes_the_name_of_a_removed_world)'` (round 8)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=a_renamed_world_keeps_its_positions)'` (round 8)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=a_renamed_world_is_still_the_current_one)'` (round 8)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=the_file_at_a_rename)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=the_keys_of_two_worlds)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=a_key_outlives_a_restart)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=a_loaded_world_with_no_event)'` (round 8)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/(^|::)the_id_outlives_a_close_of_the_file$/)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=a_journal_file_of_an_older_build)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test journal --locked -E 'test(=a_test_recomputes_the_chain)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=a_world_of_a_server_with_no_journal_file)'` (round 8)
- exit 0: `cargo nextest run -p mu-server --test host --locked -E 'test(=a_journal_that_fails_at_the_start)'` (round 8)
- exit 0: `cargo nextest run -p mu-server --test store --locked -E 'test(=a_journal_that_fails_at_an_add)'` (round 8)
- exit 0: `cargo nextest run -p mu-server --test store --locked -E 'test(=a_journal_that_works_again)'` (round 8)
- exit 0: `cargo nextest run -p mu-core --test portal --locked -E 'test(=one_world_of_two_with_no_id)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_world_of_the_backup)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_client_that_reads_the_list)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=a_restore_with_no_loaded_world)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=a_world_with_no_event_has_an_id)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=two_worlds_have_two_ids)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=the_id_outlives_a_restart)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=the_id_outlives_a_rename)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=a_world_that_is_removed_and_added_again)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=the_id_of_an_event)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=the_id_of_an_added_world)'` (round 8)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=the_id_of_the_current_world_of_a_device)'` (round 8)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=a_record_with_no_current_world)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=the_id_in_a_line_of_a_backup)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=the_id_of_a_removed_world)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=the_id_of_a_world_that_a_reload_removes)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=the_list_as_json)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=the_state_of_a_connected_world)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=the_list_as_json_with_no_server)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=the_list_with_no_flag)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test worlds --locked -E 'test(=the_id_of_the_world_in_a_script_of_the_server)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test journal_backup --locked -E 'test(=the_id_of_the_world_after_a_restore)'` (round 8)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(/(^|::)a_frozen_table_follows_the_cell$/)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_verb_with_no_server)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=the_fields_of_the_world)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=the_old_key_of_the_name_of_the_world)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=a_world_with_no_login)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=the_keys_of_the_world_table)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test world_input --locked -E 'test(=the_origin_of_a_line_from_a_client)'` (round 8)
- exit 0: `cargo nextest run -p mu-core --test scripts --locked -E 'test(=a_script_sees_the_origin_of_a_handler_line)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=the_id_on_the_span_of_a_send)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=the_id_on_the_span_of_a_command_and_of_a_connection)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=the_id_on_a_metric_of_the_journal)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test telemetry_engine --locked -E 'test(=the_gauge_after_a_restore)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=the_id_on_the_span_of_an_add)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=a_call_for_an_unknown_world)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=span_of_a_send)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=span_of_a_subscribe)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=span_of_a_failed_call)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=command_under_its_call)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=command_of_the_server)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=failed_command_span_is_error)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=connection_of_a_fake_world)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=failed_connect_span_is_error)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=closed_connection_span_is_not_error)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test telemetry_engine --locked -E 'test(=lost_connection_span_is_error)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test telemetry_engine --locked -E 'test(=journal_halt_span_is_error)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=events_of_a_world)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=lag_of_a_subscriber)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test telemetry_engine --locked -E 'test(=lagged_stream_is_counted)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test telemetry_engine --locked -E 'test(=command_past_the_depth_limit)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test telemetry_engine --locked -E 'test(=command_over_the_rate)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test telemetry_engine --locked -E 'test(=commands_at_the_rate)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test telemetry_engine --locked -E 'test(=keepalive_lines_are_counted)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test telemetry_engine --locked -E 'test(=anti_idle_lines_are_counted)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=world_that_never_connects)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=state_at_the_stop)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test telemetry_engine --locked -E 'test(=gauge_shows_reconnecting)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test telemetry_engine --locked -E 'test(=failed_tries_are_counted)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test telemetry_engine --locked -E 'test(=a_halted_world_is_counted)'` (round 8)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)a_fetch_has_a_span_and_a_count$/)'` (round 8)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)a_refused_address_marks_the_span$/)'` (round 8)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)a_kept_picture_has_no_span$/)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=the_span_of_a_search)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=a_search_with_a_short_word)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test telemetry_engine --locked -E 'test(=dropped_prompts_are_counted)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test telemetry_engine --locked -E 'test(=a_world_with_no_keepalive_counts_no_dropped_prompt)'` (round 8)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)a_refused_call_leaves_a_span$/)'` (round 8)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)the_warning_of_a_refusal_holds_no_text$/)'` (round 8)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)an_allowed_call_writes_no_warning$/)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=a_report_leaves_no_trace_in_the_export)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=the_history_of_a_removed_world_is_refused)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test world_rename --locked -E 'test(=the_name_of_a_removed_world_with_no_event)'` (round 8)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=world_ids::tests::a_rename_holds_the_kept_read_while_the_journal_moves_the_id)'` (round 8)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(=presence::tests::a_snapshot_reads_the_names_under_its_lock)'` (round 8)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=world_ids::tests::a_new_cell_keeps_a_refresh_out_while_it_asks_the_journal)'` (round 8)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=world_ids::tests::a_refresh_keeps_a_new_cell_out_while_it_asks_the_journal)'` (round 8)
- exit 0: `cargo nextest run -p mu-identity --lib --locked -E 'test(=private_file::tests::a_link_to_the_file_is_no_copy)'` (round 8)
- exit 0: `cargo nextest run -p mu-core --test portal --locked -E 'test(=the_list_gives_each_world_with_its_id)'` (round 8)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(=service::tests::a_restore_whose_caller_leaves_releases_the_worlds)'` (round 8)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(=service::tests::an_event_from_before_a_rename_goes_out_with_the_id_of_its_world)'` (round 8)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(=service::tests::a_found_line_goes_out_with_the_id_of_its_event)'` (round 8)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=journal::tests::an_event_holds_the_id_of_its_world)'` (round 8)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=journal::file::tests::an_event_holds_the_id_of_its_world)'` (round 8)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=journal::tests::a_renamed_event_keeps_the_id_of_its_world)'` (round 8)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=journal::file::tests::a_renamed_event_keeps_the_id_of_its_world)'` (round 8)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=journal::file::tests::the_id_of_an_event_is_the_key_of_its_row)'` (round 8)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=journal::file::tests::a_restored_event_holds_the_id_of_its_world)'` (round 8)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=journal::tests::a_rename_to_the_same_name_keeps_the_id)'` (round 8)
- exit 0: `cargo nextest run -p mu-core --lib --locked -E 'test(=journal::file::tests::a_rename_to_the_same_name_keeps_the_id)'` (round 8)
- exit 0: `cargo nextest run -p mu-server --test store --locked -E 'test(=a_remove_gives_the_id_that_the_world_had)'` (round 8)
- exit 0: `cargo nextest run -p mu-server --test store --locked -E 'test(=a_rename_gives_the_id_that_the_world_keeps)'` (round 8)
- exit 0: `cargo nextest run -p mu-server --test store --locked -E 'test(=an_add_gives_the_id_of_the_new_world)'` (round 8)
- exit 0: `cargo nextest run -p mu-server --test store --locked -E 'test(=a_reload_gives_the_id_of_each_changed_world)'` (round 8)

## Dropped

None.

## Lens notes

- verify: Each read check of tasks 2.3, 3.5, 4.3, 5.1, 6.1, 7.1 and 9.1 was read at head, and each document makes its statement.
- verify: This batch judged D14 for the client library only. The other batches judge the decisions and the tests of their own requirements.
- verify: Every test that the invariants I1 to I7 and I9 to I11 name exists at head. This batch read the body of the test of I9 only.
- verify: In mu-model, the only reader of the id of a world is world_info of state.rs. The commands and the requests of calls.rs still take the name, as D11 says.
- verify: This batch read only the code and the tests of the requirement in crates/mu-model. It read no read check, because batch 1 reads them.
- verify: unlisted-edge: a presence file of the format 1 at <journal>.presence.format-1 whose mode gives access to the group or to others stops the move, because keep_copy checks the copy with look. The spec text says that a presence file of that format stays and the server goes on. D7 says a private file, and the main spec counts a file that another user can read as one that the server cannot use, so this is no defect.
- verify: The defects of R-20, R-21, R-22 and R-28 are gone at head: the three tests read the rows of the presence file after the server stopped.
- verify: unlisted-edge: after a restore of a backup with no event, the journal still counts as empty, so the server accepts a second restore while the steps after the first one run. The worlds can then be released with the ids of the first restore for a moment, until the second refresh.
- verify: The exit status 1 of a start with a journal that cannot store an id was judged by a read of crates/mu-cli/src/server.rs. The scenario asks only that the start fails and names the world, and its test reads both.
- verify: unlisted-edge: RemoveWorld for a character file that a person wrote by hand and that no reload loaded gives a WorldChange with an empty world_id. The server never loaded that world, so no id exists, and the journal keeps none for the name.
- verify: unlisted-edge: mu world list --json on a server of an older build prints an error and no array, because that server gives no id. The unit test an_entry_of_a_server_that_gives_no_id covers it.
- verify: The design (D13) and the proposal say that `mu world match` gives a script the id of no world. At head, run_match of crates/mu-cli/src/world.rs runs the rules and loads no script, so the sentence has no effect there. No behavior is wrong.
- verify: unlisted-edge: a Lua state with no memory left at the first line after a restore keeps the old id for that call. D13 states that the next call writes again, and the code does so.
- verify: The six scenarios of 'The telemetry of the server names a world by its id too' hold and have tests. The grade is PARTIAL only for an AddWorld call whose caller goes away (ver-1).
- verify: This is batch 7, so it did not judge the read checks of tasks.md.
- verify: The stderr log of mu server is fixed at the level warn, so the export test alone does not read a debug line. The test a_report_leaves_no_trace_in_the_log of crates/mu-server/tests/presence.rs reads the same report at the level DEBUG, and the run of the whole crate mu-server passed.
- verify: The export test asserts that the span of ReportPresence has no mu.world.name, as the scenario asks. It does not assert that the span has no mu.world.id. The code records neither field on that path.
- verify: The export test waits for the event 4711 and not for the last of the 4800 lines, and the count of the lines is itself a metric. The session records a whole read before it takes a stop, so no realistic order of events was found in which that count is 4711 at the export.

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
| R-19 | 3 | 4 | blocker | in-change | unmet-requirement | ["path","crates/mu-client/src/presence.rs",170] | resolved | resolved in round 4 from fixed 0b08ddd5c015548f75b6b48cdd4967bc96fa2f3a | 3 |  | severity? should-fix 0.74 | The modified requirement asks for one client span for each call of the API, but PortalClient::report_presence calls ReportPresence with no call_span and no ended. So the call has no span of the kind client, and a refusal of it marks none. The code is older than this change, and D13 of the archived change presence chose it, but the delta states the sentence again with no exception. |
| R-20 | 3 | 4 | blocker | in-change | false-test | ["path","crates/mu-server/tests/presence.rs",957] | resolved | resolved in round 4 from fixed 7e97e95b6e0a8bc88247fbaf2f7e089eaa4f60a8 | 3 |  |  | The test of the scenario 'A current world that another journal does not hold' passes when the drop at the load is removed. It reads the record only through WatchPresence, and Inner::seen gives no world for an id that the journal does not hold. So a record that keeps the old id in memory and in the file gives the same answer. |
| R-21 | 3 | 4 | blocker | in-change | false-test | ["path","crates/mu-server/tests/presence.rs",1169] | resolved | resolved in round 4 from fixed 7e97e95b6e0a8bc88247fbaf2f7e089eaa4f60a8 | 3 |  |  | The test of the scenario 'A current world after a restore' passes when Inner::follow does not clear the current world of a record. After the restore the journal does not hold the old id, so the filter named() of the answer gives an empty current world for a record that still has the old id. |
| R-22 | 3 | 4 | blocker | in-change | false-test | ["path","crates/mu-server/tests/presence.rs",1200] | resolved | resolved in round 4 from fixed 7e97e95b6e0a8bc88247fbaf2f7e089eaa4f60a8 | 3 |  |  | The test of the scenario 'Two clients of a device after a restore' passes when follow does not clear the current world of an attached client, which is the code it is for. When the first client leaves, settle then puts the old id back into the record, and the filter named() of the answer hides it. |
| R-23 | 3 | 4 | blocker | in-change | unmet-requirement | ["path","crates/mu-core/src/portal.rs",514] | resolved | resolved in round 4 from fixed 7e97e95b6e0a8bc88247fbaf2f7e089eaa4f60a8 | 3 |  | severity? should-fix 0.63 | A restore counts a change of the list only if the id of a loaded world changed. With no loaded world, or with loaded worlds that already have the ids of the backup, the count stays and no stream of WatchConfig gets a message. The requirement and D6 state the count for each restore, with no condition. |
| R-24 | 3 | 4 | blocker | in-change | unmet-requirement | ["path","crates/mu-server/src/service.rs",636] | resolved | resolved in round 4 from fixed 7e97e95b6e0a8bc88247fbaf2f7e089eaa4f60a8 | 3 |  |  | The WorldChange of a removed world names the world and gives an empty world_id. The session takes the cell out of the registry before it answers the retire, and world_change reads the registry only after that. This holds for the answer of RemoveWorld and for a removed world in the answer of ReloadConfig. The requirement states no exception, and design.md records none. |
| R-25 | 3 | 4 | blocker | deviates-design | unmet-requirement | ["path","crates/mu-server/src/service.rs",303] | resolved | resolved in round 4 from fixed 7e97e95b6e0a8bc88247fbaf2f7e089eaa4f60a8 | 3 |  | severity? should-fix 0.60 | An Event of a world that the server does not list names the world and gives an empty world_id, in Subscribe and in SearchLines. The journal keeps the events and the id of a removed world, but both handlers read the id only from the registry of the listed worlds. The requirement states no exception, and design.md records none. |
| R-26 | 3 | 4 | blocker | in-change | unmet-requirement | ["path","crates/mu-core/src/lua.rs",550] | resolved | resolved in round 4 from fixed 7e97e95b6e0a8bc88247fbaf2f7e089eaa4f60a8 | 3 |  |  | A script that runs `table.freeze(mu.world)` keeps the id from before a restore for the life of its Lua state. `raw_set` of mlua refuses a read-only table, `write_id` drops that error, and it then stores the new id as written, so no later line tries again and nothing is logged. The comment beside it says that only a lack of memory can fail the set. The same skip of a retry follows a set that fails for memory. |
| R-27 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The client library makes a span for each call"] | resolved | resolved in round 4 from fixed 0b08ddd5c015548f75b6b48cdd4967bc96fa2f3a | 3 |  |  | the requirement 'The client library makes a span for each call' is PARTIAL: The sentence is: 'mu-client SHALL make one span of the kind client for each call of the API'. The call ReportPresence of PortalClient::report_presence makes no span. All five scenarios hold with tests that passed, and the rename to mu.world.name is complete in mu-client. The gap is older than this change: the archived change presence decided it in its D13, and no spec states the exception. One sentence in the delta closes it. |
| R-28 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A value with an id that the journal does not hold goes"] | resolved | resolved in round 4 from fixed 7e97e95b6e0a8bc88247fbaf2f7e089eaa4f60a8 | 3 |  |  | the requirement 'A value with an id that the journal does not hold goes' is PARTIAL: The code holds: Inner::follow drops the values, and an answer filters each unknown id. But no test fails when the drop of the current world is removed, for a record or for an attached client. The tests of three of the four scenarios read only the answer of WatchPresence, where the filter named() hides an id that stayed. See ver-1, ver-2 and ver-3. An assertion on the rows of the presence file closes the gap. |
| R-29 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A restore gives each world the id of the backup"] | resolved | resolved in round 4 from fixed 7e97e95b6e0a8bc88247fbaf2f7e089eaa4f60a8 | 3 |  |  | the requirement 'A restore gives each world the id of the backup' is PARTIAL: The ids hold, and both scenarios have a test that fails without its behavior. The code breaks this part of the sentence: "The server SHALL then count one change of the list of the worlds in each stream of `WatchConfig`". Input: a server with --wait-for-restore and no loaded world, with an open WatchConfig stream, restores a backup with events. Portal::refresh_ids finds no changed id and skips the count, so the stream gets no message. The same holds if each loaded world already has the id of the backup. |
| R-30 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The API gives the id of a world beside its name"] | resolved | resolved in round 4 from fixed 7e97e95b6e0a8bc88247fbaf2f7e089eaa4f60a8 | 3 |  |  | the requirement 'The API gives the id of a world beside its name' is PARTIAL: The five scenarios hold and have tests. The code breaks the sentence "Seven messages of the API SHALL hold the id of the world that they name, beside its name." Input 1: RemoveWorld for the disconnected world alpha/bryn answers a WorldChange with world alpha/bryn and an empty world_id (ver-1). Input 2: after that remove, Subscribe from 1 gives the old events of alpha/bryn with an empty world_id (ver-2). The section Not covered of design.md lists neither input. Fix the code, or state the exception for a world that the server does not list in the requirement. |
| R-31 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The key id of mu.world holds the id of the world"] | resolved | resolved in round 4 from fixed 7e97e95b6e0a8bc88247fbaf2f7e089eaa4f60a8 | 3 |  |  | the requirement 'The key id of mu.world holds the id of the world' is PARTIAL: All three scenarios hold and have a test that fails without the behavior. The sentence "WHEN a restore gives the world another id, the script SHALL read the new id from its next line on." fails for one input: a script that runs `table.freeze(mu.world)` at its load. The write of the new id into the read-only table fails, `write_id` drops the error and marks the id as written, so the script reads the old id until its scripts load again. ver-1 names the lines. |
| R-32 | 4 | 5 | should-fix | in-change | drift | ["path","crates/mu-proto/proto/mu/v1/portal.proto",782] | resolved | resolved in round 5 from fixed ed9d772355c32930070a538966e31514be0dc35d | 4 |  |  | The schema comment of WorldChange.world_id says that the field is empty for a world that left the list. D10, the delta spec and the code give the id that the journal keeps. The author of a client, such as the one of issue 924, reads the wrong contract. |
| R-33 | 4 | 5 | should-fix | in-change | drift | ["path","crates/mu-proto/proto/mu/v1/portal.proto",233] | resolved | resolved in round 5 from fixed ed9d772355c32930070a538966e31514be0dc35d | 4 |  |  | The schema comment of Event.world_id says that the field is empty for an event of a world that the server does not list. D10, the delta spec and the code give the id that the journal keeps. |
| R-34 | 4 | 5 | should-fix | in-change | wrong-behaviour | ["path","crates/mu-server/src/service.rs",1710] | resolved | resolved in round 5 from fixed ed9d772355c32930070a538966e31514be0dc35d | 4 |  |  | The span of each successful AddWorld is exported with the attribute mu.world.name two times. add_world marks the name at its start, and record_world after the add records the name again beside the id. The OpenTelemetry layer and SDK append each record and replace nothing, and OTLP forbids two attributes with one key. The test the_id_on_the_span_of_an_add reads only the first match, so it does not see this. |
| R-35 | 4 | 5 | should-fix | in-change | drift | ["artifact",["design.md","D14: The telemetry"],"Each such place of the server also writes `mu.world.id` from `WorldIds::get`, or from the cell of the session (D3)."] | resolved | resolved in round 5 from fixed ed9d772355c32930070a538966e31514be0dc35d | 4 |  |  | ver-7.2: D14 says that each place of the server that writes mu.world.name also writes mu.world.id. Three log events that can name a listed world write only the name: the refused connect of the server, the failed retire, and the failed refresh of an id. Each has the registry of the ids at hand. The design records no deviation. The spans and the metrics are complete, so no grade changes.; ver-8.1: D14 says that each place of the server that writes the name field also writes mu.world.id. The warning of a connect that the server made, and the error of a retire that failed, name a listed world and write only mu.world.name. The other log lines of a listed world, such as the ones of the session and of a search, write both fields. |
| R-36 | 4 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","unmatched-failure"],"mise run check && mise run docs:check"] | accepted | ticket: none; reason: The failed run is the known flaky test a_pane_behind_another_one of crates/mu-cli/tests/presence.rs, issue 938. It fails under load on main at 00cd32fa too, this change does not touch that file, and nine other full runs passed. Sean accepted the row on 2026-12-27. |  | operator override |  | a verification run failed and matches no matrix row: exit 100 |
| R-37 | 5 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","verification-failed"],"A world with no login: crates/mu-cli/tests/world_input.rs: a_world_with_no_login"] | accepted | ticket: none; reason: The run ended with the exit code 102, because cargo metadata failed before the test ran. The same command passed right after, and the record holds both runs. Sean accepted the row on 2026-12-27. |  | operator override |  | covered row 'A world with no login' failed its verification run |
| R-38 | 6 | 7 | should-fix | in-change | wrong-behaviour | ["path","crates/mu-core/src/world_ids.rs",133] | resolved | resolved in round 7 from fixed 920e6fa7b46ba68477691b0f5a78c4879ca8b63c | 6 |  |  | WorldIds::rename drops the kept read only after the journal released its lock, so a short window of the stale read stays. Order: after the retire, a stream sends an event of the old name, and `held` keeps the names. The journal commits the new name. Before `forget_stored` runs, the stream reads the next page, which has the new name, and `held` finds no cell and no entry. That Event names the new world with an empty world_id. The window needs a preempted thread, and it ends with the call. |
| R-39 | 6 | 6 | should-fix | in-change | drift | ["artifact",["design.md","D3: One registry keeps the id of each listed world"],"the registry keeps that read until a world leaves the list or a restore ends"] | accepted | ticket: none; reason: The gap of design decision D3 is listed in follow-up issue 954. An edit of design.md now forces a full verify pass. |  |  |  | D3 names two moments that end the kept read of WorldIds::held: a world that leaves the list and the end of a restore. The code now also ends it at a rename, through the new WorldIds::rename, which D3 and D5 do not name. A person who follows D3 can call Journal::rename_world directly again and bring the stale read back. |
| R-40 | 8 | 8 | blocker | in-change | unmet-requirement | ["artifact",["specs/telemetry/spec.md","Requirement: The telemetry of the server names a world by its id too"],"The span of a call of `AddWorld` that added a world SHALL carry the id of that world."] | fixed | 90cf9f5c2590f9b253a8b9ebc761b6d87d350287 | 8 |  | severity? should-fix 0.70 | The span of an AddWorld call that added a world has no mu.world.id if the caller goes away before the answer. Store::add_world finishes the add in a task of its own, but the handler records the id only after it awaits that task. If the 30 s limit of the client ends, or a person stops the verb, during a slow store of the password or a slow read of the secret of an autoconnect, the handler is dropped. Its span then closes with the name alone, and the world is listed. The same late read of the registry also misses the id if another call removes or renames the new world before the handler runs again. |
| R-41 | 8 | 8 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The telemetry of the server names a world by its id too"] | fixed | 90cf9f5c2590f9b253a8b9ebc761b6d87d350287 | 8 |  |  | the requirement 'The telemetry of the server names a world by its id too' is PARTIAL: All six scenarios hold with tests that passed. The code breaks the sentence "The span of a call of `AddWorld` that added a world SHALL carry the id of that world." Input: a client calls AddWorld with a password whose store is slow, and the call ends by its 30 s limit or by a stop of the client. The store still adds and lists the world, as the spec config-store asks for a write whose caller goes away. The handler is dropped before record_id, so its span has mu.world.name and no mu.world.id. ver-1 names the lines. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .changes/unreleased/Changed-20261227-112723.133.yaml | 57e6e2192bb190fd5867781d357f5be3d3823f15 | sha256:17f1b6d21a84b70d5df8150b944e70adcc6b3ea3eebebcbde3b6cdf00e3ceeec |
| crates/mu-cli/src/backup_format.rs | 57076eb0e1f56c4dd8a271ffc71b9faa3a22fd5b | sha256:175510da66e076ba623e4d936c7822aa96f2bc1ab7896a6ed29fc2420d1c06b3 |
| crates/mu-cli/src/world.rs | f157ef7f3b610312048cab4b59c95f80dd1e25ba | sha256:f65f1213c8aaeea3baf494dae908c18a49bccbe1ae89f52bb2e312063670e106 |
| crates/mu-cli/tests/client_library.rs | 5d92c03ec8cf80ebc2419afae484a4094fa80b60 | sha256:5b932316ae6bc160c4fcfb5981e27cf6358eb403b29ec9281286aa2d8725cfed |
| crates/mu-cli/tests/fixtures/journal-format-4.db.hex | 04851bf2addd20376bde0cac88a8018c25be8fc9 | sha256:ac7a03d24cc33e77a86197768b2af18f60ea38faa797937467013be33f38bd32 |
| crates/mu-cli/tests/journal.rs | 256acab28fd3a5c2c81ec428394af8ce298c1fa3 | sha256:02f813bdd0a822533eeff4712796d0e0353e965c8329d3312424aa99c06dc6a0 |
| crates/mu-cli/tests/journal_backup.rs | 7fd11f1bd393f09927ae43ac09c626682c73e279 | sha256:c4d399c75bb39a1b175afd8ca20a8698a33bd4c28747f3ec09a272f04a36be03 |
| crates/mu-cli/tests/support/mod.rs | d2cfc4cd4e1e4969cc7988a943cc570cda0bec7d | sha256:5bf43e8b961d8fa061e240046bb92206727ea9a2af507badd61d70260a0d344d |
| crates/mu-cli/tests/telemetry.rs | a0d0e163be9b0b71fee9b298a2aebafb9d497fd2 | sha256:7f7fa7058df28a82635be7414eba437464a026a49c3edcf9286842c2781cb933 |
| crates/mu-cli/tests/telemetry_engine.rs | 7db731ed63fdb36f5c7ab5c15c5d00cadb1797df | sha256:3facd24f3863ce1cdd59e1fd9ebdde8666cb595f29267e4f453156ca73badfa0 |
| crates/mu-cli/tests/world_input.rs | e8da116f1c8ec6a585566684fea44273f4ce9eaa | sha256:334b915893ef4282d283cafde6dbffd797e65dbec6fd034aa498b9bf227a3f56 |
| crates/mu-cli/tests/world_rename.rs | aa10e22e92233fb3f903e9c204bc4b9c4c16fdd1 | sha256:9e779cbd2aaaab2657095a7a80539d20bef1e427ac251a7ac2d016f417007a29 |
| crates/mu-cli/tests/worlds.rs | ed7baefeb998803a28c6b0197cbc39e4f2fb4ada | sha256:3e0696df6a74ab1e2d147c043566f08cc3541f0c641d369544ded1a230791f2e |
| crates/mu-client/src/telemetry.rs | db0cefc9cfb42bb970383b80b9b1a6d4410ca926 | sha256:60d72ab52254ebcd919797d27a34336745ee01f8414c74da22114093b2dcaca2 |
| crates/mu-config/src/format_copy.rs | fc94b77d12533450239e191d12c3995088a6badd | sha256:3236e96d30ebb744442e89f639e9550bad33bc2b99b26529954f5340bc92ba30 |
| crates/mu-config/src/lib.rs | ea562a86447bb5ec1dd08120a032cbfe7fefc452 | sha256:74556bd2b4286704c0730de8baa2a65ce282995cf234e9a06b4d2a8db0c69482 |
| crates/mu-core/src/event.rs | edd0f188132a6104ad6961804ad36c4828613f64 | sha256:9a6d85ed99d36bf5946f0c602bb4a3ba9a868f07519f63f87b13c959e432c88b |
| crates/mu-core/src/journal.rs | 0f2aa74f52ae7e992f586dbea7779eae5bd76111 | sha256:f19b3573ab40f6e02e7be44c62a9ec7da1a1ceb07d8a1a6995fb66b0920459ee |
| crates/mu-core/src/journal/contract.rs | 292905b0efe7b2066e171063ae167a22f20d2861 | sha256:92bab379ce020fe217a3f80de9e2fc2a9604b80683c13d6798732dc75845d435 |
| crates/mu-core/src/journal/file.rs | 62f93d3778426f46c1bd96d5b2108c5d36691b7e | sha256:8d285fec74f80c2ab978f5ac2618b7055e17ab1d84d51f8c4a293c6bdb8bddd7 |
| crates/mu-core/src/journal/migrate.rs | 2f69227fb89271209cf7f5c121131161f2251ba6 | sha256:51e753360accaa962d2662f643ced62a5e0c439322395f738907f37be16eadac |
| crates/mu-core/src/lib.rs | 0c1e9d96a4874fc93ab8b13938ad067415466cfa | sha256:892648ceb2f31701a33f73501ae8190d8879be14d26059debec7962fc2ae236b |
| crates/mu-core/src/lua.rs | bc21e50a3a2f9ca14e9549d3a2ece348cacfec34 | sha256:eeb807bda7cc5a24d1b3abe707024f36385be54da44d8acefd418054f0856785 |
| crates/mu-core/src/player_names.rs | 107703597f16f0d367ccde0a7298bb441aea2127 | sha256:5e4610e050e5b1c437d387611594fef5277fb6ca896b86ffcb3e17ddbe67c2e5 |
| crates/mu-core/src/portal.rs | 8f9b331eb6392e68ef3ca537009dcaaea46e34c6 | sha256:4033c0bd4d81de62e3cea39cce87e7f94ac51d81c626ebd9675aef6581db1bab |
| crates/mu-core/src/registry.rs | 077aaa8ec7b510a714ad3f3183931d7bf2939ee8 | sha256:fd7f94756353b4242e3e61bddb2d39eb734a74b634dccd9189a29cab803add81 |
| crates/mu-core/src/session.rs | c3fe74ef09e471be2253d3b6786b0c2ac00e4731 | sha256:d3a97b0b8add774bfe3d3b6e05a75766849a2fae85a00c984aeffbb0980c2572 |
| crates/mu-core/src/world_ids.rs | 022fa51c5f559624b15344c04fd7d79ea2b588d2 | sha256:aed939a6345cb796403d9e30a16ce01738e9c31f22fb83a034389a0d884c035a |
| crates/mu-core/tests/hook_contract.rs | 9cb8c9d9ba0d5557fccc1ad3c34bc43c3e329d61 | sha256:dced1b8a9c6d6ff4b1a8c584862661003326d98dbbcda2020b48e18a11fedea3 |
| crates/mu-core/tests/portal.rs | 8e5d171e6551741d68f4093f9b56c507b9319bee | sha256:b05740b512318fa1a35a807bc2956033c315abb6d40d12176b0f2664236d5161 |
| crates/mu-core/tests/scripts.rs | aa823119ac16e9d9f1012a2d1ec8f468c8d74ec6 | sha256:dced1b8a9c6d6ff4b1a8c584862661003326d98dbbcda2020b48e18a11fedea3 |
| crates/mu-core/tests/support/mod.rs | a506742b0bc3d594a51bd6ca0552dcbd7e8c9677 | sha256:f6a818eab15a9e581f630f2832b1e5f0491c613c1e5269ce0378b3cd6302be20 |
| crates/mu-identity/src/private_file.rs | f5c7ff5c84bbf7f0118d57ba12f1fb3a0e2c31f8 | sha256:93dc86781912e9d778777061739cdef3878a507b5fb338c2c9b6d1082a09668c |
| crates/mu-model/src/edge.rs | 11d847b387d589b5e10891148561b304502674bb | sha256:d15df419ac3cb913d77dc1c91127a75f76bdb0d83660be7f3292006cf69ce637 |
| crates/mu-model/src/state.rs | 2dea59dfd86cf7e401168aae7cd23fdb614d903c | sha256:62a8a725e36ff459805c086f2fef1440747124f1067a1014dc34737c66feda19 |
| crates/mu-model/src/state/session.rs | 169d76a5f9c0e9677b11815f68c51ff25035cfb0 | sha256:c1150f1700a67ee76a15201d296e863217d9ee2fa5969b78f79e33cc1451016f |
| crates/mu-model/src/state/tests.rs | 919d7c37c35dc7a5e5ef34e5dd9a6b391b2dd028 | sha256:4e79d36fc39bface3b7539db017e80c94d717fee9910d0268e1415bc816e9f7d |
| crates/mu-model/tests/snapshot.rs | 9b82a3e28be0ef6fbdc4895181fe7b970b012041 | sha256:8555bddb2506ce1e00ce169fb8acdb9ea05d6480984dd4be856fdd2bf0a2d13b |
| crates/mu-proto/proto/mu/v1/portal.proto | 763b164eca97e2a8c2d17194df7e0702c17b42d4 | sha256:336a7ce07c490e8de2e607a9379cdc604cc68d527fb0b3cb8a55b3922b2e88e1 |
| crates/mu-proto/src/lib.rs | ce4e1f92ddcaccee74cb06887cf2c530842813ee | sha256:efc09473e0122f9c79536a63c90da5d822fafc2ed5dc70e69afa69ac76a6013d |
| crates/mu-server/src/backup.rs | 5092c28c9486ad6782a208025a7e1eafcc995ab0 | sha256:e0b2d4b18eb33b0a00dfe6aaf20e0ed8617db38de4791b8b71ceb44f0731b569 |
| crates/mu-server/src/convert.rs | fbe5dedbd209b1c507f547cc7544bbf347075a10 | sha256:83cce204c770e6bcfcd25a7081d96f4d34556ce53539b75001b8342bb44c8167 |
| crates/mu-server/src/devices/api.rs | d5ddebfe8b9b3d3017a38a268f9c09d62fe36f5b | sha256:046ebc0dc3c181e0ceb3bc09a4e2265a71198b289715d664313a62ba84ef0afc |
| crates/mu-server/src/host.rs | 5797fe3d0149abede59e3f0ac7dfe677de4797e0 | sha256:619000f2351a66de39cd554d7d384586548bce3bd467c33cb16d4689d657e551 |
| crates/mu-server/src/images.rs | 8b69ab4d7f167d0707c5d8e58945a0c08e5db22b | sha256:890ce0c80aa91777bcce5cd42d89ecd7c0abe8bfe9a0a5b43f5f252b2a838cca |
| crates/mu-server/src/images/tests.rs | f6bc2d4876d9ad5f63f6f26a5744328d2ab27a58 | sha256:f5ca71634261f16c7d9d15b3b1db4d5eec9c1fe16bc464549a168468286f194c |
| crates/mu-server/src/presence.rs | cbfb8d53fa10d94280e8b9f4037d0e67e4416c22 | sha256:df0cbb2536e34c093aa8acefdbc58c98d795631c76dc08167232d120a7b80776 |
| crates/mu-server/src/presence/api.rs | a450b3448f4c3726557f64a65b91f91e36437280 | sha256:e529102dda7998435017fee5de0853e5cda5685a4b58f7d421ddb80f58781dc2 |
| crates/mu-server/src/presence/store.rs | e1d01e10965186559ab973f133eb8d8bd762214b | sha256:48f7dcaf77726ada204244be3f1e76389e489272a16df4882169fc69a30899ab |
| crates/mu-server/src/presence/tests.rs | a433a9ffe9413c65cb7e760d4fe4c486e8be0b60 | sha256:a8d3413f45493a3fb177856c2924012f9968980530cae4bec9aabd5b7e83c3db |
| crates/mu-server/src/serve.rs | b7eee661f860ff382462b05f212faeb88215f884 | sha256:9b1ad04fdd6e11739e8b1475b8badd4ff012d231223185cabc87b73c71e8745c |
| crates/mu-server/src/service.rs | c73aac081b2774aa02f1a092bbe521093965d5f7 | sha256:1a54e48557ad5ea6edbe7068a035f36588eafcec9972f6f68ec7d29bdbcd7c25 |
| crates/mu-server/src/store.rs | 3c5959fcfe9b93dd436085ad002577b2f290abd8 | sha256:bd9e70adc63c18ff16c33ead822c5d285a314c8ed70d7655100cfb3407de5b43 |
| crates/mu-server/src/store/rename.rs | 858ac4c9e957308b6c6f838df3a81da67f6f8e39 | sha256:4c272a3c8f939293ce9773bc634832f785567ef617ef2edf725ffe20371b387e |
| crates/mu-server/src/store/worlds.rs | c5f47f7e9fcce672e12397483da1d3639e9fa2f4 | sha256:271307f566b35e9e8be2ebe0b01439b0a303334ddd241dcc7627a80d375b1649 |
| crates/mu-server/src/test_api.rs | e702e8283719f5a02606e0a287455ab1024bd733 | sha256:7ebb051a16c649771d163211251023755b8da3677b726021ee85a25862123b47 |
| crates/mu-server/tests/devices.rs | f111aba486585a5208c88954e3d419325d4c29b8 | sha256:65a82c74f504d6ad4b8c22cea8fd6103fe5436cc7baaa98043972a12ba1bd34b |
| crates/mu-server/tests/host.rs | ec879b45b7a4fadfeb822d91f6a156b914b4bc41 | sha256:6dcc500d4081c31df46e089a32cb53a290413946519666a205171c20fbcc685f |
| crates/mu-server/tests/live_games.rs | ffb30fd6abcfe46a193d3723607000096ef1ecf6 | sha256:dced1b8a9c6d6ff4b1a8c584862661003326d98dbbcda2020b48e18a11fedea3 |
| crates/mu-server/tests/presence.rs | 8e8ecbfaa7da9ca6907d82717394ad85b525fb4c | sha256:8b96648987879f62aca263715df9641500d392b781d9844dd0338cfbff6ff4e9 |
| crates/mu-server/tests/store.rs | d4170e7863f89a63b362f499af248ac556f95afe | sha256:bccb6f7f6a687f6e493a4fe3cfa5bc3a722f79090bac153f2e68ed5290dbd2e2 |
| crates/mu-server/tests/support/mod.rs | 6690ecafac881567411c44fbd7afa9ab616ff831 | sha256:bd54a4ae108ebdd3554caeb35f1f811de7a42c287e620e70d0378b63b6d23ade |
| docs/src/content/docs/contributing/stored-data.md | 4ba05dcc07e0005bcbefb33bfcd270d729a17b14 | sha256:57a016cd823f60b1ae6f1821255869e4da7a0f3e4653ccf764f6a8189857d8fd |
| docs/src/content/docs/decisions/ids-and-names.md | e59ab68ad90d6df1e9561bdb647a19d19befb6c9 | sha256:0e6f5229fc74672ce0b2cdcdccdcbcae71b4f5e07661d7fa6c0eb81aee23bcc9 |
| docs/src/content/docs/decisions/journal-storage.md | 9f0a67ff42ca0efacba2aec71917a63b773e949b | sha256:4ed9e627bdddbf27d1a8a184511df188156bf25b61878f5e3fd2388b9efbcf80 |
| docs/src/content/docs/decisions/presence.md | 10c840f8b9f3d8e254a9b7c8c7fad2c44f0b5182 | sha256:5bead57fc345cdbe7d716084ea75bb7eba59a1993fa6f6e96dd7ea41816bbdb8 |
| docs/src/content/docs/decisions/telemetry.md | 3064bd4ee5cc2c41fc9f55fdd0fd49d1728840c0 | sha256:16c33b073c18ea2edb53a8fd67b2b3e9de3b81725b0471e5af49f78443865104 |
| docs/src/content/docs/glossary.md | 7c4a9023b01a11ed59b83453bbb6f8e6fab7d683 | sha256:4981373c6c39d696aabef4cbed5fb35e6e9cede3a2d0c73db900385ff2b08289 |
| docs/src/content/docs/guides/configuration.md | 9eb971b52e96c3128b020eff4b73399e48d76b25 | sha256:69ebeda10253bb1e7ec925faa1c15c04ebabf9523b0b2397559a7a9ee14b134c |
| docs/src/content/docs/guides/devices.md | 079d058bf03554c7a6631b3f7b0a0325f3b49f1e | sha256:726b199e7c0d1b1bd525e2cb799df088fdfb43d8376dbf370734b8487e1800cb |
| docs/src/content/docs/guides/journal-backup.md | 95de41a554a068f733417a218e4e71668f583e6f | sha256:981e3f8f258f8948b7b84f14a976e89c731fbbe3424aa73e0ab4bbd154233c5d |
| docs/src/content/docs/guides/telemetry.md | daf1dcf585bfccdb5cc390b112db88d308068f1d | sha256:f3520680f55e713444ff30011012a2520cf2f860c04d1512bbaeb63a370a50c6 |
| openspec/changes/world-id/.openspec.yaml | 385ccbe5b11441954e5b96676b60624374d1dc5a |  |
| openspec/changes/world-id/clarify.md | 7a5c8bfbfc4bdc2ed68c72b03505186c0de85dd6 |  |
| openspec/changes/world-id/design.md | 35a7dbed97becaaf325c76ea7493c859d12a773e |  |
| openspec/changes/world-id/explore.md | 0d58221a9527430c7a27b0dfc2dd1d5452dfa907 |  |
| openspec/changes/world-id/proposal.md | f6683c2b638441fb02cdddcf0e0b3f3a2540def4 |  |
| openspec/changes/world-id/specs/client-connection/spec.md | f139e99a4355a38ca4384670f2ad8131c7bfaac8 |  |
| openspec/changes/world-id/specs/client-model/spec.md | 53d1e783b380dfdd56d81fd201bd19197a0382d3 |  |
| openspec/changes/world-id/specs/device-presence/spec.md | 554b74ac199a9fac19410c7cf90d85e5d8d3cddd |  |
| openspec/changes/world-id/specs/event-journal/spec.md | 7d5acdf7d378515ba3c018c4f5f4fd7c922d1d45 |  |
| openspec/changes/world-id/specs/ids-and-names/spec.md | cae4bf211f6f43aec1be1d301ccaf68458353178 |  |
| openspec/changes/world-id/specs/lua-scripts/spec.md | d4cc2e5295fb4024a8c012ccacaa1f90f44620d5 |  |
| openspec/changes/world-id/specs/telemetry/spec.md | 8cef59ce271377c2930f677efb6c8d32cced9098 |  |
| openspec/changes/world-id/specs/world-rename/spec.md | dcedf89f749b2345b2ec3b68a32c7b0293a72ef0 |  |
| openspec/changes/world-id/tasks.md | sha256:f0702e215c2eec78d60b80630b8f6be0fd7b382a537815e39828d54ff5f294d7 |  |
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
