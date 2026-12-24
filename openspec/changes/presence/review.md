---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-24T00:40:48+00:00
head: b8aebece40b2b969cbaca99f10ffe271370a7c0c
round: 5
next_id: 39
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
| R-27 | verify | blocker | in-change | the requirement 'A read position stops before an unseen line' is PARTIAL: Each of the four scenarios holds and has a test. The sentence breaks on one input: "If none is unseen, it SHALL report the number of the last line of the stream." Line 10 in combat and main is hidden, line 11 in main is seen, and the core reports 9 for main. The window loses the focus, and then the position 10 of the person for combat comes from another client. No line of main is unseen, so the position must be 11, but the core reports 9 until the pane counts as visible again. See ver-1. | review > requirement — "A read position stops before an unseen line" | change the code or the test so that the requirement is met, or change the delta spec | new-evidence |  | unmet-requirement |
| R-32 | verify | blocker | in-change | A position that an unseen line held back stays too low after another client showed that line, unless the pane counts as visible at that moment. Input, with the layout of the scenario `An older line in a hidden output`: line 10 in combat and main is hidden, and line 11 in main is seen, so the core reports 9 for main. The window then loses the focus, or the person goes to another world, or the idle time ends. The position 10 of the person for combat comes from another client. No line of main is unseen now, so the position must be 11. `Sight::learn` removes the unseen number but moves no position, and `State::look` returns early, so the core still reports 9. Line 11 keeps its mark on each other client although the person saw it here. | crates/mu-model/src/server.rs:166 — "self.look(None);" | Remember for each world the streams that had a seen line on this client, also when their position was 0. After `Sight::cover`, compute the position of each of these streams again and raise it, with no condition on the focus, the use or the visible panes. Add a test to crates/mu-model/tests/presence.rs: lines 10 and 11 as above, `window_focus(false)`, the position 10 of the person for combat, and then the position 11 for main. |  | severity? should-fix 0.67 | wrong-behaviour |
| R-33 | verify | blocker | deviates-design | A world that left the list with a mark and came back keeps the mark after the person read each of its lines on another client. `Sight::forget` turns the unseen news into the flag `keeps_mark`, which only a visit clears. Input: line 10 of `beta/bryn` in main gives the mark, one list has no `beta/bryn`, the next one has it again, and the position 10 of the person for main comes. The snapshot still marks `beta/bryn`. The requirement keeps the mark only for a text that came back. D7 states this behavior, but neither the requirement nor `## Not covered` does. | crates/mu-model/src/state/sight.rs:307 — "keeps_mark: sight.has_news(),"; scope basis: design.md > D7: What the core counts as seen — "If the world had news, it keeps the mark until the next visit." | Choose one. In the code: keep the streams and the last news number of each unseen entry of a world that left the list, apart from `keeps_mark`, and drop them when a position of the person covers them. Or in the plan: state the exception in the requirement, or list the input under `## Not covered` of design.md. For the code, add a test that extends `a_world_that_comes_back_to_the_list_keeps_its_mark` with the position of the person. |  | scope? in-change 0.63; severity? should-fix 0.72 | wrong-behaviour |
| R-34 | verify | blocker | in-change | `a_memory_journal_makes_no_file` cannot fail when a server with a journal in memory makes a presence file. The choice between a file and memory is in `crates/mu-cli/src/server.rs`: only the arm of a journal file calls `presence_file`. The test runs none of that code. It gives `presence_file(None)` itself, and that call alone keeps the file away. With the same memory journal and a path, as in `the_presence_after_a_restart`, the server does make the file. No test of `mu-cli` reads or names a `.presence` file, so a default path in the memory arm passes each test. The removal of line 444, after which the program keeps no presence over a restart, also passes each test. | crates/mu-server/tests/presence.rs:494 — "let host = home.host(journal.clone()).presence_file(None);" | Add a test to `crates/mu-cli/tests/presence.rs` that runs `mu server` with `--journal-kind memory` and a data directory of the test, lets a client report and leave, stops the server, and finds the record but no `.presence` file. Add one with the journal file `j.db` that reports, restarts the server, and finds `j.db.presence` and the record of the client. |  |  | false-test |
| R-36 | verify | blocker | in-change | the requirement 'The position of the person clears the mark' is PARTIAL: Each of the six scenarios holds and has a test. The sentence breaks on one input: "WHEN the read position of the person covers each line and each lost connection that gave a world its mark, the core SHALL remove the mark." Line 10 of beta/bryn gives the mark, the world leaves the list and comes back, and the position 10 of the person comes. The snapshot still marks beta/bryn until a visit. D7 states this, but neither the requirement nor Not covered does, so the spec or the code must change. See ver-2. | review > requirement — "The position of the person clears the mark" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-37 | verify | blocker | in-change | the requirement 'The core reports its presence' is PARTIAL: The code holds for the whole sentence and each scenario. The scenario `Only keys` has no test that fails when the wait counts from the last key and not from the report before: `only_keys_wait_ten_seconds` makes each change at the moment of the first report, so both give 10 seconds. Only the test must change. See ver-3. | review > requirement — "The core reports its presence" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-38 | verify | blocker | in-change | the requirement 'The presence survives a restart' is PARTIAL: The code does what the requirement states. The tests do not prove the scenario `A journal in memory`: its test gives `presence_file(None)` itself, so it passes also if a server with a journal in memory gets a path for the file. That choice, and the name `<journal>.presence`, are in crates/mu-cli/src/server.rs lines 442 to 451, and no test covers those lines. The other three scenarios have a full test on a server that gets its path from the test. A test of the built `mu server` with each kind of journal closes the gap, see ver-1. | review > requirement — "The presence survives a restart" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-35 | verify | should-fix | in-change | `only_keys_wait_ten_seconds` makes all 500 changes of the last use at the moment of the first report, and no time passes between them. The scenario has a key each second for 9 seconds, and a report when the report before is 10 seconds old. Code that waits 10 seconds from the last key, `Instant::now() + USE_WAIT` in the place of `sent + USE_WAIT`, gives the same 10 seconds in this test. That code never reports while a person types, and no test fails. | crates/mu-client/src/presence.rs:264 — "for used_ms in 1_001..=1_500 {" | Poll the reports while the time moves: for each of 9 seconds, change `used_ms`, advance the paused clock by one second and assert that no report is ready. Then assert that the report comes 10 seconds after the first report, with the time of the last key. |  |  | false-test |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 43e4a4cc656add4f44783a79a96a9790ee70878f | f84445230d135d820fc6d304176e41a7ba093ae3bc4f2f3edaf4fc7019465b1a | b240769d02e3 | changes-requested | 15 | 0 | 0 | 0 |  |
| 2 | plan | check | f06e28f518f738a252cf6fac7d89455e86c487ef | f858caef912215f57a5dafe18accc851c8cdc74ecffeb067192e3e3ff9bc9828 | dca9c659ca3b | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | 89908e88640f0b64fd367acbde4bd23e58d61a97 | 9e0b5784bbd53d192dc8b9b13b56bdfb4e07984cbcaa836e167c33d41189c686 | dca9c659ca3b | changes-requested | 16 | 0 | 0 | 15 |  |
| 4 | implementation | retry | 4e794dcc24fe0c9e7625a6f5458cd811ca7540be | 9fa1458953deaf979c60ed31466fefe7d713c60687dee64904e4f143ae9ca4cc | dca9c659ca3b | approve | 0 | 0 | 0 | 16 |  |
| 5 | implementation | pass | b8aebece40b2b969cbaca99f10ffe271370a7c0c | 3b082cbb2d23e2d9f9f235721666eb8a4fe553c778ec94864cb49c9d37a1dc45 | 9192f7efaded | changes-requested | 7 | 0 | 0 | 0 |  |

## Judge

judge: 8 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| The calls that need the scope read | MET | crates/mu-server/src/access/policy.cedar:10 — "action == Action::"mu.v1.ViewService","; crates/mu-proto/proto/mu/v1/portal.proto:45 — "rpc WatchPresence(WatchPresenceRequest) returns (stream WatchPresenceResponse);"; crates/mu-server/src/access/tests.rs:36 — "("/mu.v1.ViewService/WatchPresence", Scope::Read),"; crates/mu-server/src/access/tests.rs:153 — "assert_eq!(code, expected, "{path} at {scope:?}");" |  | 5 |
| The calls that need the scope play | MET | crates/mu-server/src/access/policy.cedar:17 — "action in [Action::"mu.v1.PlayService", Action::"mu.v1.LayoutService"],"; crates/mu-proto/proto/mu/v1/portal.proto:74 — "rpc ReportPresence(stream ReportPresenceRequest) returns (ReportPresenceResponse);"; crates/mu-server/src/access/tests.rs:43 — "("/mu.v1.PlayService/ReportPresence", Scope::Play),"; crates/mu-server/src/access/tests.rs:153 — "assert_eq!(code, expected, "{path} at {scope:?}");"; crates/mu-server/tests/devices.rs:1054 — "assert_eq!(code, ErrorCode::PermissionDenied);" |  | 5 |
| The calls that only the host can make | MET | crates/mu-server/src/access/policy.cedar:39 — "principal.listener == "unix""; crates/mu-server/src/access.rs:217 — ""this works only on the host of the server".to_owned()"; crates/mu-proto/proto/mu/v1/portal.proto:180 — "rpc ForgetDevices(ForgetDevicesRequest) returns (ForgetDevicesResponse);"; crates/mu-server/src/access/tests.rs:65 — "("/mu.v1.DeviceService/ForgetDevices", Scope::Owner),"; crates/mu-server/src/access/tests.rs:183 — "Some("this works only on the host of the server")"; crates/mu-server/src/access/tests.rs:197 — "assert_eq!(answer.into_owned().devices, []);" |  | 5 |
| The table seen sets when a line counts as seen | MET | crates/mu-config/src/layer.rs:104 — ".filter(\|minutes\| *minutes <= Self::MAX)"; crates/mu-config/src/layer.rs:304 — "#[serde(deny_unknown_fields, rename_all = "kebab-case")]"; crates/mu-server/src/store.rs:900 — "seen: merged.seen.unwrap_or_default().rules(),"; crates/mu-cli/src/config_verb.rs:172 — ""seen.idle-minutes" => Some(toml::Value::Integer(reply.seen.idle_minutes.into())),"; crates/mu-model/src/configure.rs:47 — "self.sight.set_rules(rules);"; crates/mu-cli/tests/config_store.rs:1089 — "assert!(has_line(&output, "seen.idle-minutes = 10 # default"));"; crates/mu-cli/tests/config_store.rs:1102 — "let of_all = "seen.terminal-focus = false # clients/global.toml";"; crates/mu-cli/tests/config_store.rs:1117 — "assert_eq!(stderr(&output), "", "{device}");"; crates/mu-cli/tests/config_store.rs:1134 — "bad_seen("idle-minutes = 1441", "idle-minutes").await;"; crates/mu-model/tests/presence.rs:135 — "assert_eq!(position(&rig, ARIA, "main"), Some(10));" |  | 5 |
| The fields of a client layer | MET | crates/mu-config/src/layer.rs:113 — "#[serde(deny_unknown_fields)]"; crates/mu-config/src/layer.rs:129 — "pub seen: Option<Seen>,"; crates/mu-server/src/store.rs:528 — "Err(error) => return State::Bad(Notice::whole(path, &error.to_string())),"; crates/mu-core/src/world/parse.rs:56 — "ConfigError::field(place, path, "is not a valid field or value")"; crates/mu-cli/tests/config_store.rs:1072 — "one_line_with(&show_dir(&dir).await, &["clients/global.toml", "server"]);"; crates/mu-cli/tests/config_store.rs:1145 — "one_line_with(&show_dir(&dir).await, &["clients/global.toml:1:"]);"; crates/mu-cli/tests/config_store.rs:1161 — "one_line_with(&output, &["clients/global.toml"]);"; crates/mu-cli/tests/config_store.rs:1518 — "one_line_with(&show_dir(&dir).await, &["clients/global.toml", "layout"]);"; crates/mu-cli/tests/config_store.rs:1619 — ""world-layouts.\\"alpha/aria\\" = \\"bare\\" # clients/global.toml"" |  | 5 |
| When a line counts as seen | MET | crates/mu-model/src/state/sight.rs:238 — "(self.window_focus \|\| !self.rules.terminal_focus)"; crates/mu-tui/src/run.rs:307 — "model.tell_shown();"; crates/mu-tui/src/update.rs:284 — "core.window_focus(true);"; crates/mu-model/tests/presence.rs:98 — "assert_eq!(position(&rig, ARIA, "main"), Some(seen), "{minutes}");"; crates/mu-model/tests/presence.rs:123 — "assert_eq!(position(&rig, ARIA, "main"), Some(10));" |  | 5 |
| The lines that a pane shows | MET | crates/mu-model/src/state/sight.rs:404 — "is_routed && in_tab && !(kind == Kind::Prompt && matches!(pane.owner, Owner::Worlds(_)))"; crates/mu-model/tests/presence.rs:152 — "[Some(11), None]"; crates/mu-model/tests/presence.rs:167 — "assert_eq!(position(&rig, ARIA, "pages"), None);"; crates/mu-model/tests/presence.rs:183 — "assert_eq!(position(&rig, BRYN, "main"), None);" |  | 5 |
| A read position stops before an unseen line | PARTIAL | crates/mu-model/src/state/sight.rs:149 — "\|first\| first - 1,"; crates/mu-model/src/state.rs:439 — "if self.load.is_some() \|\| !self.sight.counts(self.now) {"; crates/mu-model/tests/presence.rs:210 — "[Some(9), None]" | Each of the four scenarios holds and has a test. The sentence breaks on one input: "If none is unseen, it SHALL report the number of the last line of the stream." Line 10 in combat and main is hidden, line 11 in main is seen, and the core reports 9 for main. The window loses the focus, and then the position 10 of the person for combat comes from another client. No line of main is unseen, so the position must be 11, but the core reports 9 until the pane counts as visible again. See ver-1. | 5 |
| The position of the person clears the mark | PARTIAL | crates/mu-model/src/state/sight.rs:361 — "entry.cover(self.person.read(id, &entry.streams));"; crates/mu-model/src/state/sight.rs:307 — "keeps_mark: sight.has_news(),"; crates/mu-model/tests/unseen.rs:469 — "assert!(!unseen(&rig, BRYN));" | Each of the six scenarios holds and has a test. The sentence breaks on one input: "WHEN the read position of the person covers each line and each lost connection that gave a world its mark, the core SHALL remove the mark." Line 10 of beta/bryn gives the mark, the world leaves the list and comes back, and the position 10 of the person comes. The snapshot still marks beta/bryn until a visit. D7 states this, but neither the requirement nor Not covered does, so the spec or the code must change. See ver-2. | 5 |
| A visit clears the mark on one client | MET | crates/mu-model/src/state/sight.rs:288 — "world.visited = world.visited.max(last.unwrap_or(0));"; crates/mu-model/src/state.rs:554 — "self.visit_focused();"; crates/mu-model/tests/unseen.rs:537 — "assert_eq!((unseen(&rig, BRYN), reported(&rig)), (false, vec![]));"; crates/mu-model/tests/unseen.rs:549 — "assert_eq!((unseen(&rig, BRYN), reported(&rig)), (false, vec![]));" |  | 5 |
| A lost connection that no output shows | MET | crates/mu-model/src/state/sight.rs:391 — "if kind == Kind::Lost && routed.is_empty() {"; crates/mu-model/tests/presence.rs:312 — "assert_eq!(position(&rig, BRYN, "main"), Some(20));" |  | 5 |
| The core reports its presence | PARTIAL | crates/mu-client/src/presence.rs:141 — "(false, true) => Some(sent + USE_WAIT),"; crates/mu-client/src/presence.rs:257 — "assert_eq!((seqs(&report), seconds), (vec![100], 1));"; crates/mu-client/src/presence.rs:264 — "for used_ms in 1_001..=1_500 {" | The code holds for the whole sentence and each scenario. The scenario `Only keys` has no test that fails when the wait counts from the last key and not from the report before: `only_keys_wait_ten_seconds` makes each change at the moment of the first report, so both give 10 seconds. Only the test must change. See ver-3. | 5 |
| The core goes on with no presence | MET | crates/mu-client/src/presence.rs:110 — "refusal: Refusal::PermissionDenied,"; crates/mu-client/src/presence.rs:104 — "reopen.pause().await;"; crates/mu-model/tests/drive.rs:280 — "assert_eq!(server.core.snapshot().alert, None);"; crates/mu-model/tests/drive.rs:310 — "("laptop", vec![(ARIA, 1)])"; crates/mu-cli/tests/remote.rs:290 — "wait_tabs(&on_host, "[alpha/aria] beta/bryn*").await;" |  | 5 |
| Another journal clears the positions | MET | crates/mu-model/src/state/sight.rs:328 — "let kept = if same { last } else { 0 };"; crates/mu-model/src/state/sight.rs:356 — "if self.person.journal != self.journal {"; crates/mu-model/tests/unseen.rs:566 — "("another", vec![("main".to_owned(), 5)])" |  | 5 |
| A shown line gives the unseen mark | MET | crates/mu-model/src/server.rs:317 — "let news = lost \|\| self.is_news(index, event, streams, keys);"; crates/mu-model/src/server.rs:349 — "loud_keys.contains(key) && !(prompt && matches!(key.owner, Owner::Worlds(_)))"; crates/mu-model/src/state.rs:433 — "self.focused() != Some(world) && self.sight.has_news(world)"; crates/mu-model/src/state/sight.rs:266 — "entry.unseen.clear();"; crates/mu-model/tests/unseen.rs:116 — "assert!(marks(&rig, \|rig\| rig.line(BRYN, "news")));"; crates/mu-model/tests/unseen.rs:320 — "assert!(!marks(&rig, \|rig\| rig.next_event(prompt_in("> ", &["chat"]))));"; crates/mu-model/tests/unseen.rs:445 — "assert!(!marks(&rig, \|rig\| rig.line_in(BRYN, "news", &["chat"])));"; crates/mu-model/tests/unseen.rs:447 — "assert!(marks(&rig, \|rig\| rig.line_in(BRYN, "news", &["chat"])));" |  | 5 |
| A lost connection gives the unseen mark | MET | crates/mu-model/src/server.rs:217 — "&& self.session.at(index).state() == WorldStatus::Connected;"; crates/mu-model/src/server.rs:312 — "(true, _) => Kind::Lost,"; crates/mu-model/src/state/sight.rs:361 — "entry.cover(self.person.read(id, &entry.streams));"; crates/mu-model/tests/unseen.rs:175 — "assert!(marks(&rig, \|rig\| rig.next_event(disconnected())));"; crates/mu-model/tests/unseen.rs:185 — "assert!(!marks(&rig, \|rig\| rig.next_event(disconnected())));"; crates/mu-model/tests/unseen.rs:339 — "assert!(marks(&rig, \|rig\| rig.next_event(disconnected())));"; crates/mu-model/tests/unseen.rs:397 — "assert!(marks(&rig, \|rig\| rig.next_event(disconnected())));"; crates/mu-model/tests/unseen.rs:460 — "assert!(!unseen(&rig, BRYN));" |  | 5 |
| An attached client gets a new configuration | MET | crates/mu-server/src/store.rs:1686 — "let changed = current.store_hash != part.store_hash;"; crates/mu-server/src/service.rs:641 — "store_hash: parts.borrow_and_update().store_hash().to_owned(),"; crates/mu-client/src/events.rs:233 — "stream = None;"; crates/mu-model/src/server.rs:124 — "let stale = self.follow.hash(hash);"; crates/mu-model/src/configure.rs:50 — "for text in notices.iter().filter(\|text\| !last.contains(text)) {"; crates/mu-cli/tests/client.rs:1725 — ".wait_top("the focus", \|top\| top.contains("[beta/bryn]"))"; crates/mu-cli/tests/client.rs:1767 — "alt_n_moves_the_focus(&mut client).await;"; crates/mu-cli/tests/client.rs:1793 — "alt_n_moves_the_focus(&mut client).await;"; crates/mu-cli/tests/client.rs:1804 — "assert_eq!(client.dims_right_of_the_divider("> hello"), [true; 7]);"; crates/mu-cli/tests/client.rs:1824 — ".any(\|row\| support::is_warning(row) && row.contains("clients"))" |  | 5 |
| A line of mu device list shows the presence | MET | crates/mu-cli/src/device_verb.rs:239 — "_ if device.attached => "attached".to_owned(),"; crates/mu-cli/src/device_verb.rs:240 — "None => "not attached".to_owned(),"; crates/mu-cli/src/device_verb.rs:297 — "device.current_world.clone().unwrap_or_else(none),"; crates/mu-cli/tests/pairing.rs:499 — "assert_eq!([&*row.scope, &*row.paired], ["host", "-"]);"; crates/mu-cli/tests/pairing.rs:502 — "assert_eq!([&*row.world, &*row.hash], ["alpha/aria", "-"]);"; crates/mu-cli/tests/pairing.rs:511 — "assert_eq!([&*row.presence, &*row.world], ["not attached", "-"]);" |  | 5 |
| mu device list shows the paired devices | MET | crates/mu-server/src/devices/api.rs:221 — "devices.sort_by(\|a, b\| a.name.cmp(&b.name));"; crates/mu-server/src/devices/api.rs:98 — "let paired = self.devices().list().map_err(\|error\| file_status(&error))?;"; crates/mu-cli/src/device_verb.rs:256 — "return "no devices\\n".to_owned();"; crates/mu-cli/tests/pairing.rs:489 — "assert_eq!([&*row.presence, &*row.world], ["attached", "alpha/aria"]);"; crates/mu-cli/tests/pairing.rs:521 — "assert_eq!(starts, [["laptop", "play"], ["laptop", "host"]]);"; crates/mu-cli/tests/pairing.rs:527 — "assert_eq!(devices(&server).await, NO_DEVICES);"; crates/mu-cli/tests/pairing.rs:668 — "fails_naming(&output, &["j.db.devices", "0644"]);" |  | 5 |
| A device is attached while a client reports | MET | crates/mu-server/src/presence.rs:158 — "self.presence.detach(self.client);"; crates/mu-server/tests/presence.rs:288 — "reader.until(\|message\| holds(message, "desk", false)).await;"; crates/mu-server/src/presence/tests.rs:140 — "assert!(rig.record(&desk).unwrap().is_attached);"; crates/mu-server/tests/presence.rs:311 — "assert_eq!(server.state().await.records, []);" |  | 5 |
| The record holds the last use and the current world | MET | crates/mu-server/src/presence.rs:547 — ".max_by_key(\|(id, client)\| (client.last_used_ms, **id));"; crates/mu-server/src/presence/tests.rs:150 — "assert_eq!(rig.current_world(&desk).as_deref(), Some(ARIA));"; crates/mu-server/src/presence/tests.rs:160 — "assert_eq!(rig.current_world(&desk).as_deref(), Some(BRYN));"; crates/mu-server/src/presence/tests.rs:173 — "assert_eq!(rig.record(&desk), Some(left));" |  | 5 |
| The clock of the server gives the time of the last use | MET | crates/mu-server/src/presence.rs:496 — ".saturating_sub_unsigned(report.used_ago_ms)"; crates/mu-server/src/presence/tests.rs:181 — "assert_eq!(rig.record(&desk).unwrap().last_used_ms, NOW - 10_000);"; crates/mu-server/src/presence/tests.rs:188 — "assert_eq!(rig.record(&desk).unwrap().last_used_ms, 0);" |  | 5 |
| The connection identifies a paired device | MET | crates/mu-server/src/presence/api.rs:94 — "Some(hash) => Key::Paired(hash),"; crates/mu-server/tests/devices.rs:985 — "assert_eq!(message.records.len(), 1);"; crates/mu-server/tests/devices.rs:1002 — "assert_eq!(shown, [("laptop", true, true), ("laptop", false, true)]);"; crates/mu-server/tests/devices.rs:1020 — "assert_eq!(shown, [("tablet", Some("alpha/aria"))]);"; crates/mu-server/tests/presence.rs:376 — "assert!(message.contains("My Laptop"), "{message}");" |  | 5 |
| A read position only goes forward | MET | crates/mu-server/src/presence.rs:532 — ".map_or(has_room, \|position\| position.seq < to.seq);"; crates/mu-server/src/presence/tests.rs:221 — "assert_eq!(rig.position(&laptop, ARIA, "main"), Some(80));"; crates/mu-server/src/presence/tests.rs:230 — "assert_eq!(rig.position(&Owner::Device(desk), ARIA, "main"), Some(100));" |  | 5 |
| The server ignores a position that it cannot use | MET | crates/mu-server/src/presence.rs:513 — "if seq == 0 \|\| seq > last \|\| !(known.has_world)(&world) {"; crates/mu-server/src/presence/tests.rs:210 — "assert_eq!(rig.current_world(&desk), None);"; crates/mu-server/src/presence/tests.rs:240 — "assert_eq!(rig.position(&Owner::Person, BRYN, "main"), None);"; crates/mu-server/src/presence/tests.rs:249 — "assert_eq!(rig.person("chat"), None);"; crates/mu-server/src/presence/tests.rs:261 — "assert_eq!(rig.person("main"), None);" |  | 5 |
| A world has the positions of at most 256 streams | MET | crates/mu-server/src/presence.rs:529 — "let has_room = streams.len() < STREAMS_MAX;"; crates/mu-server/src/presence/api.rs:129 — "let stream = StreamName::new(&position.stream).ok()?;"; crates/mu-server/src/presence/tests.rs:276 — "assert_eq!(rig.position(&owner, ARIA, "s256"), None, "{owner:?}");" |  | 5 |
| WatchPresence gives the records and the positions | MET | crates/mu-server/src/presence.rs:350 — ".filter(\|(.., position)\| after.is_none_or(\|after\| position.revision > after))"; crates/mu-server/tests/presence.rs:326 — "assert_eq!(message.positions, [position(ARIA, "main", 10)]);"; crates/mu-server/tests/presence.rs:363 — "assert_eq!(reader.next().await.records, []);"; crates/mu-server/tests/presence.rs:345 — "assert!(read < 100, "{read} messages for 1000 reports");"; crates/mu-server/tests/devices.rs:1051 — "assert_eq!(first.positions, [position("alpha/aria", "main", 10)]);" |  | 5 |
| The presence survives a restart | PARTIAL | crates/mu-server/src/presence.rs:382 — "let result = store::write(&target, &mut file, &changes);"; crates/mu-cli/src/server.rs:444 — ".presence_file(Some(beside(&path, ".presence")))"; crates/mu-server/tests/presence.rs:412 — "assert_eq!(state.positions(), ["alpha/aria main 10"]);"; crates/mu-server/tests/presence.rs:472 — "assert_eq!(server.state().await.positions(), ["alpha/aria main 10"]);"; crates/mu-server/tests/presence.rs:494 — "let host = home.host(journal.clone()).presence_file(None);" | The code does what the requirement states. The tests do not prove the scenario `A journal in memory`: its test gives `presence_file(None)` itself, so it passes also if a server with a journal in memory gets a path for the file. That choice, and the name `<journal>.presence`, are in crates/mu-cli/src/server.rs lines 442 to 451, and no test covers those lines. The other three scenarios have a full test on a server that gets its path from the test. A test of the built `mu server` with each kind of journal closes the gap, see ver-1. | 5 |
| A presence file that the server cannot use | MET | crates/mu-server/src/presence.rs:213 — "tracing::warn!("the presence of the devices stays in memory: {error}");"; crates/mu-identity/src/private_file.rs:249 — ".filter(\|header\| header.application_id == i64::from(kind.application_id))"; crates/mu-server/tests/presence.rs:518 — "assert_eq!(fs::read(home.file()).unwrap(), bytes);"; crates/mu-server/tests/presence.rs:525 — "assert_eq!(warnings, 1, "{}", log.text());" |  | 5 |
| The positions belong to one journal | MET | crates/mu-server/src/presence.rs:577 — ".filter(\|(.., position)\| is_other \|\| position.seq > last)"; crates/mu-server/src/serve.rs:138 — "let (presence, saver) = Presence::open(presence_file, journal.as_ref(), paired.as_ref());"; crates/mu-server/src/service.rs:2015 — "self.presence.follow(self.portal.journal().as_ref());"; crates/mu-server/tests/presence.rs:599 — "assert_eq!(state.positions(), [""; 0]);"; crates/mu-server/tests/presence.rs:630 — "assert_eq!(server.state().await.positions(), ["alpha/aria main 60"]);"; crates/mu-server/tests/presence.rs:657 — "assert_eq!(message.positions, [position(ARIA, "main", 10)]);" |  | 5 |
| A renamed world keeps its positions | MET | crates/mu-server/src/presence.rs:613 — "positions.insert(new.clone(), moved);"; crates/mu-server/src/store/rename.rs:197 — "renamed();"; crates/mu-server/tests/presence.rs:714 — "assert_eq!(message.positions, [position(ANN, "main", 10)]);"; crates/mu-server/tests/presence.rs:733 — "assert_eq!(worlds, [("attic", Some(ANN)), ("desk", Some(ANN))]);" |  | 5 |
| A revoke removes the record of the device | MET | crates/mu-server/src/devices/api.rs:148 — ".revoke(name, \|hash\| presence.remove_device(hash))"; crates/mu-server/src/devices/registry.rs:223 — "removed(&device.key.hash());"; crates/mu-server/src/presence.rs:226 — ".filter(\|key\| matches!(key, Key::Paired(hash) if !paired.contains(hash)))"; crates/mu-server/src/serve.rs:137 — "let paired = devices.keys().ok();"; crates/mu-server/tests/devices.rs:1108 — "assert_eq!(message.records, []);"; crates/mu-server/tests/devices.rs:1109 — "assert_eq!(message.positions, [position("alpha/aria", "main", 10)]);"; crates/mu-server/src/devices/api.rs:372 — "assert_eq!(rig.records(), [] as [bool; 0]);"; crates/mu-server/tests/presence.rs:684 — "assert_eq!(stored(&home, RECORDS), Some(1));"; crates/mu-server/tests/presence.rs:692 — "assert_eq!(stored(&home, RECORDS), Some(0));" |  | 5 |
| mu device forget removes records of the host | MET | crates/mu-cli/src/device_verb.rs:176 — "device.on_host && !device.attached"; crates/mu-cli/src/device_verb.rs:123 — "let _ = writeln!(text, "{name}: forgotten");"; crates/mu-server/src/presence.rs:329 — "!is_attached && inner.remove(&key)"; crates/mu-config/src/names.rs:213 — "self.glob.matches(device)"; crates/mu-cli/tests/presence.rs:257 — "assert_eq!(out, "test-1: forgotten\\ntest-2: forgotten\\n");"; crates/mu-cli/tests/presence.rs:267 — "assert_eq!(names(&client).await, ["test-10"]);"; crates/mu-cli/tests/presence.rs:285 — "assert_eq!((&*out, &*err), ("test-1: forgotten\\n", ""));"; crates/mu-cli/tests/presence.rs:292 — "forget(&server, &["--yes"], 2).await;"; crates/mu-cli/tests/presence.rs:299 — "forget(&server, &["test-*", "--all", "--yes"], 2).await;" |  | 5 |
| mu device forget asks first | MET | crates/mu-cli/src/device_verb.rs:159 — "if !args.yes && !is_wanted(&found).await {"; crates/mu-cli/src/device_verb.rs:217 — "crate::report(&format_args!("{name:width$}  {}", presence(device, &zone)));"; crates/mu-cli/src/password.rs:105 — "matches!(answer, "y" \| "yes")"; crates/mu-cli/tests/presence.rs:307 — "verb.err("test-1  last used ").await;"; crates/mu-cli/tests/presence.rs:310 — "assert!(text.contains("Forget this device? [y/N]"), "{text}");"; crates/mu-cli/tests/presence.rs:320 — "assert_eq!(names(&client).await, ["test-1"]);"; crates/mu-cli/tests/presence.rs:330 — "assert!(text.contains("Forget these 2 devices? [y/N]"), "{text}");"; crates/mu-cli/tests/presence.rs:331 — "assert_eq!(names(&client).await, Vec::<String>::new());" |  | 5 |
| mu device forget names what it cannot remove | MET | crates/mu-cli/src/device_verb.rs:196 — "format!("{name}: a paired device stays, and mu device revoke {name} removes it")"; crates/mu-cli/src/device_verb.rs:202 — ".map(\|pattern\| format!("{}: no client on the host has this name", pattern.as_str()));"; crates/mu-cli/src/device_verb.rs:126 — "if stays { ExitCode::from(1) } else { printed }"; crates/mu-server/src/presence.rs:327 — "let is_attached = inner.clients.values().any(\|client\| client.key == key);"; crates/mu-cli/tests/presence.rs:340 — "assert!(err.contains("desk") && err.contains("attached"), "{err}");"; crates/mu-cli/tests/presence.rs:349 — "assert!(err.contains("mu device revoke laptop"), "{err}");"; crates/mu-cli/tests/presence.rs:357 — "assert!(err.contains("attic"), "{err}");"; crates/mu-cli/tests/presence.rs:365 — "assert_eq!(out, "test-1: forgotten\\n");"; crates/mu-cli/tests/presence.rs:378 — "assert!(text.contains("test-1: a client is attached"), "{text}");" |  | 5 |
| Metrics of the presence | MET | crates/mu-server/src/presence.rs:415 — ""monotonic_counter.mu.presence.reports" = 1_u64,"; crates/mu-server/src/presence.rs:434 — ""gauge.mu.presence.attached" = self.clients.len() as u64,"; crates/mu-server/tests/presence.rs:776 — "assert_eq!(log.last("gauge.mu.presence.attached="), "1");"; crates/mu-server/tests/presence.rs:777 — "assert_eq!(log.count(reports), 4);" |  | 5 |
| The span of a report ends early | MET | crates/mu-server/src/presence/api.rs:47 — "let first = traced(ctx, async {"; crates/mu-server/src/service.rs:717 — "ended(&span, result)"; crates/mu-cli/tests/telemetry.rs:1554 — "assert!(report.end_time_unix_nano <= send.start_time_unix_nano);"; crates/mu-cli/tests/telemetry.rs:1567 — "assert!(!is_error(&one_span(&collector, REPORT)));"; crates/mu-cli/tests/telemetry.rs:1588 — "assert_eq!(code.as_deref(), Some("invalid_argument"));" |  | 5 |
| The telemetry holds no presence | MET | crates/mu-server/src/presence/api.rs:56 — "with_known(api, \|known\| attached.report(report_of(report), known));"; crates/mu-server/src/service.rs:699 — "span.record("rpc.connect_rpc.error_code", error.code.as_str());"; crates/mu-cli/tests/telemetry.rs:1617 — "assert_eq!(attribute(&report, "mu.world"), None);"; crates/mu-cli/tests/telemetry.rs:1621 — "assert!(!has_word(&export, word), "the export holds {word}");"; crates/mu-server/tests/presence.rs:799 — "assert!(!words.any(\|word\| word == "4711"), "{text}");" |  | 5 |
| The client reads the focus of its window | MET | crates/mu-tui/src/run.rs:130 — "screen::report_focus(terminal.backend_mut(), &restore)?;"; crates/mu-tui/src/screen.rs:250 — "DecPrivateModeCode::FocusTracking,"; crates/mu-tui/src/update.rs:282 — "TermEvent::FocusOut => core.window_focus(false),"; crates/mu-tui/src/update.rs:377 — "model.core().used();"; crates/mu-model/src/state/sight.rs:196 — "window_focus: true,"; crates/mu-cli/tests/client.rs:843 — "assert!(holds(&client.output(), on.as_bytes()));"; crates/mu-cli/tests/client.rs:847 — "client.wait_output("the mode off", off.as_bytes()).await;"; crates/mu-cli/tests/presence.rs:136 — "assert!(position(&server, "alpha/aria", "main").await < seq);"; crates/mu-cli/tests/presence.rs:148 — "wait_position(&session.server.client(), "alpha/aria", "main", seq).await;"; crates/mu-tui/tests/update.rs:5936 — "assert_eq!(used_at(1_000, TermEvent::FocusIn), 1_000);" |  | 5 |
| Only a drawn pane at its newest row counts | MET | crates/mu-tui/src/view.rs:1084 — "if state.anchor().is_none() && !area.is_empty() {"; crates/mu-tui/src/view.rs:182 — "model.at_newest.retain(\|pane\| !covered.contains(pane));"; crates/mu-tui/src/run.rs:307 — "model.tell_shown();"; crates/mu-cli/tests/presence.rs:191 — "assert!(position(&server, "alpha/aria", "main").await < seq);"; crates/mu-cli/tests/presence.rs:213 — "assert!(position(&server, "alpha/aria", "chat").await < chat);"; crates/mu-tui/tests/update.rs:6045 — "assert_eq!(client.position("main"), Some(1));"; crates/mu-tui/tests/update.rs:6079 — "assert_eq!(positions(&client), (Some(1), None));" |  | 5 |
| The tab of a world marks unseen news | MET | crates/mu-tui/src/view.rs:1205 — "let mark = if world.unseen { "*" } else { "" };"; crates/mu-model/src/state.rs:433 — "self.focused() != Some(world) && self.sight.has_news(world)"; crates/mu-model/src/server.rs:313 — "_ if !shown \|\| !can_be_news(event) => return,"; crates/mu-model/src/state/sight.rs:288 — "world.visited = world.visited.max(last.unwrap_or(0));"; crates/mu-tui/tests/app.rs:501 — "assert_eq!(top(&mut app), "[alpha/aria] beta/bryn*");"; crates/mu-tui/tests/app.rs:2836 — "assert_eq!(top(&mut app), "[alpha/aria] beta/bryn");"; crates/mu-tui/tests/app.rs:2943 — "assert_eq!(top(&mut app), "[alpha/aria] beta/bryn");"; crates/mu-tui/tests/app.rs:2962 — "assert_eq!(top(&mut app), "[alpha/aria] beta/bryn");"; crates/mu-tui/tests/app.rs:2970 — "assert_eq!(top(&mut app), "[alpha/aria] beta/bryn*");"; crates/mu-tui/tests/app.rs:2978 — "assert_eq!(top(&mut app), "[alpha/aria] beta/bryn*");"; crates/mu-cli/tests/presence.rs:99 — "wait_tabs(&desk, "[alpha/aria] beta/bryn").await;"; crates/mu-cli/tests/presence.rs:122 — "wait_tabs(&client, "[alpha/aria] beta/bryn").await;" |  | 5 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| A caller with the scope read | crates/mu-server/src/access/tests.rs: each_call_has_the_scope_of_the_spec | covered | pass | 5 |
| A caller with the scope play | crates/mu-server/src/access/tests.rs: each_call_has_the_scope_of_the_spec | covered | pass | 5 |
| A play call with the scope read | crates/mu-server/src/access/tests.rs: each_call_has_the_scope_of_the_spec | covered | pass | 5 |
| A device with the scope owner | crates/mu-server/src/access/tests.rs: no_device_can_manage_devices | covered | pass | 5 |
| A device with a lower scope | crates/mu-server/src/access/tests.rs: no_device_can_manage_devices | covered | pass | 5 |
| The Unix socket | crates/mu-server/src/access/tests.rs: the_unix_socket_can_list_devices | covered | pass | 5 |
| The defaults | crates/mu-cli/tests/config_store.rs: the_defaults_of_seen | covered | pass | 5 |
| One field for one device | crates/mu-cli/tests/config_store.rs: one_field_of_seen_for_one_device | covered | pass | 5 |
| The lowest and the highest number | crates/mu-cli/tests/config_store.rs: the_lowest_and_the_highest_number_of_seen | covered | pass | 5 |
| A number below 0 | crates/mu-cli/tests/config_store.rs: a_number_of_seen_below_0 | covered | pass | 5 |
| A number that is too high | crates/mu-cli/tests/config_store.rs: a_number_of_seen_that_is_too_high | covered | pass | 5 |
| An unknown field of seen | crates/mu-cli/tests/config_store.rs: an_unknown_field_of_seen | covered | pass | 5 |
| A reload | crates/mu-model/tests/presence.rs: a_reload_that_turns_a_rule_off | covered | pass | 5 |
| A server table | crates/mu-cli/tests/config_store.rs: a_server_table | covered | pass | 5 |
| An unknown field | crates/mu-cli/tests/config_store.rs: an_unknown_field | covered | pass | 5 |
| Not TOML | crates/mu-cli/tests/config_store.rs: not_toml | covered | pass | 5 |
| A file that cannot be read | crates/mu-cli/tests/config_store.rs: a_file_that_cannot_be_read | covered | pass | 5 |
| The three new fields | crates/mu-cli/tests/config_store.rs: the_three_new_fields | covered | pass | 5 |
| A layout table | crates/mu-cli/tests/config_store.rs: a_layout_table | covered | pass | 5 |
| An unknown field of tabs | crates/mu-cli/tests/config_store.rs: an_unknown_field_of_tabs | covered | pass | 5 |
| A world layouts table | crates/mu-cli/tests/config_store.rs: a_world_layouts_table | covered | pass | 5 |
| A visible pane | crates/mu-model/tests/presence.rs: a_visible_pane | covered | pass | 5 |
| A pane that is scrolled back | crates/mu-model/tests/presence.rs: a_pane_that_is_scrolled_back | covered | pass | 5 |
| A window with no focus | crates/mu-model/tests/presence.rs: a_window_with_no_focus | covered | pass | 5 |
| A client that nobody uses | crates/mu-model/tests/presence.rs: a_client_that_nobody_uses | covered | pass | 5 |
| Both rules are off | crates/mu-model/tests/presence.rs: both_rules_are_off | covered | pass | 5 |
| A tab of a stream | crates/mu-model/tests/presence.rs: a_tab_of_a_stream | covered | pass | 5 |
| A tab of persons | crates/mu-model/tests/presence.rs: a_tab_of_persons | covered | pass | 5 |
| A prompt and an output of all worlds | crates/mu-model/tests/presence.rs: a_prompt_and_an_output_of_all_worlds | covered | pass | 5 |
| An older line in a hidden output | crates/mu-model/tests/presence.rs: a_position_stops_before_an_unseen_line | covered | pass | 5 |
| Each line is seen | crates/mu-model/tests/presence.rs: each_line_is_seen | covered | pass | 5 |
| A typed text | crates/mu-model/tests/presence.rs: a_typed_text_moves_no_position | covered | pass | 5 |
| A line that no output shows | crates/mu-model/tests/presence.rs: a_line_that_no_output_shows | covered | pass | 5 |
| The person read the line on another client | crates/mu-model/tests/unseen.rs: the_person_read_the_line_elsewhere | covered | pass | 5 |
| One of two lines | crates/mu-model/tests/unseen.rs: one_of_two_lines | covered | pass | 5 |
| A client that starts | crates/mu-model/tests/unseen.rs: a_core_that_starts_with_positions | covered | pass | 5 |
| Positions that come before the journal | crates/mu-model/tests/unseen.rs: positions_that_come_before_the_journal | covered | pass | 5 |
| Positions that come between two lines of the load | crates/mu-model/tests/unseen.rs: positions_between_two_lines_of_the_load | covered | pass | 5 |
| A text that came back | crates/mu-model/tests/unseen.rs: a_text_that_came_back_keeps_its_mark | covered | pass | 5 |
| A line in a hidden pane | crates/mu-model/tests/unseen.rs: a_visit_reports_no_hidden_line | covered | pass | 5 |
| A line during a visit that nobody saw | crates/mu-model/tests/unseen.rs: a_line_during_a_visit_that_nobody_saw | covered | pass | 5 |
| A layout with no line of the disconnect | crates/mu-model/tests/presence.rs: a_layout_with_no_line_of_the_disconnect | covered | pass | 5 |
| Many lines in one second | crates/mu-client/src/presence.rs: many_lines_make_one_report | covered | pass | 5 |
| Only keys | crates/mu-client/src/presence.rs: only_keys_wait_ten_seconds | partial | pass | 5 |
| Nothing changes | crates/mu-client/src/presence.rs: nothing_goes_out_while_nothing_changes | covered | pass | 5 |
| A new current world | crates/mu-client/src/presence.rs: a_new_world_goes_out_at_once | covered | pass | 5 |
| A device with the scope read | crates/mu-cli/tests/remote.rs: a_client_with_the_scope_read_clears_nothing | covered | pass | 5 |
| A lost connection to the server | crates/mu-model/tests/drive.rs: a_core_reports_again_after_a_loss | covered | pass | 5 |
| A restored journal | crates/mu-model/tests/unseen.rs: another_journal_clears_the_positions | covered | pass | 5 |
| A line in main | crates/mu-model/tests/unseen.rs: a_shown_line_marks | covered | pass | 5 |
| A line of another shown stream | crates/mu-model/tests/unseen.rs: a_shown_line_of_another_stream_marks | covered | pass | 5 |
| A line that no output shows | crates/mu-model/tests/unseen.rs: a_line_that_no_output_shows_does_not_mark | covered | pass | 5 |
| A shown line of a quiet stream | crates/mu-model/tests/unseen.rs: a_shown_line_of_a_quiet_stream_does_not_mark | covered | pass | 5 |
| A line of a quiet stream and a stream that is not quiet | crates/mu-model/tests/unseen.rs: a_line_of_a_quiet_and_a_loud_stream_marks | covered | pass | 5 |
| A line that only an output of all worlds shows | crates/mu-model/tests/unseen.rs: a_line_that_only_an_output_of_all_worlds_shows_marks | covered | pass | 5 |
| A prompt with text | crates/mu-model/tests/unseen.rs: a_prompt_with_text_marks | covered | pass | 5 |
| A prompt that no output shows | crates/mu-model/tests/unseen.rs: a_prompt_that_no_output_shows_does_not_mark | covered | pass | 5 |
| A prompt that only an output of all worlds shows | crates/mu-model/tests/unseen.rs: a_prompt_that_only_an_output_of_all_worlds_shows_does_not_mark | covered | pass | 5 |
| A custom event of a script | crates/mu-model/tests/unseen.rs: a_custom_event_that_an_output_shows_marks | covered | pass | 5 |
| A custom event that no output shows | crates/mu-model/tests/unseen.rs: a_custom_event_that_no_output_shows_does_not_mark | covered | pass | 5 |
| An echo event of a script | crates/mu-model/tests/unseen.rs: the_echo_of_a_script_marks | covered | pass | 5 |
| A line that a visible output of all worlds shows | crates/mu-model/tests/unseen.rs: a_line_that_a_visible_output_of_all_worlds_shows | covered | pass | 5 |
| The connection drops | crates/mu-model/tests/unseen.rs: a_lost_connection_marks | covered | pass | 5 |
| A lost connection that no output shows | crates/mu-model/tests/unseen.rs: a_lost_connection_that_no_output_shows_marks | covered | pass | 5 |
| A list that is older than a connect | crates/mu-model/tests/unseen.rs: a_lost_connection_after_a_list_older_than_a_connect_marks | covered | pass | 5 |
| A failed attempt to reconnect | crates/mu-model/tests/unseen.rs: a_failed_attempt_to_reconnect_does_not_mark | covered | pass | 5 |
| A world that never connected | crates/mu-model/tests/unseen.rs: a_disconnect_of_a_world_that_was_not_connected_does_not_mark | covered | pass | 5 |
| A disconnect that the person saw on another client | crates/mu-model/tests/unseen.rs: a_disconnect_that_the_person_saw_elsewhere | covered | pass | 5 |
| A new binding works without a restart | crates/mu-cli/tests/client.rs: a_new_binding_works_without_a_restart | covered | pass | 5 |
| A reload while the stream is down | crates/mu-cli/tests/client.rs: a_reload_while_the_stream_is_down | covered | pass | 5 |
| A reload across a server restart | crates/mu-cli/tests/client.rs: a_reload_across_a_server_restart | covered | pass | 5 |
| A bad layer after a reload | crates/mu-cli/tests/client.rs: a_bad_layer_after_a_reload | covered | pass | 5 |
| A clients directory that turns unlistable | crates/mu-cli/tests/client.rs: a_clients_directory_that_turns_unlistable | covered | pass | 5 |
| A client on the host | crates/mu-cli/tests/pairing.rs: a_list_shows_a_client_on_the_host | covered | pass | 5 |
| A paired device that never attached | crates/mu-cli/tests/pairing.rs: a_device_that_never_attached | covered | pass | 5 |
| A connected device | crates/mu-cli/tests/pairing.rs: a_list_shows_a_connected_device | covered | pass | 5 |
| No device | crates/mu-cli/tests/pairing.rs: a_list_with_no_device | covered | pass | 5 |
| One name on the host and on a paired device | crates/mu-cli/tests/pairing.rs: one_name_gives_two_lines | covered | pass | 5 |
| A client attaches and leaves | crates/mu-server/tests/presence.rs: a_client_attaches_and_leaves | covered | pass | 5 |
| Two clients of one device | crates/mu-server/src/presence/tests.rs: two_clients_of_one_device | covered | pass | 5 |
| A client that only reads | crates/mu-server/tests/presence.rs: a_client_that_only_reads | covered | pass | 5 |
| The client that was used last | crates/mu-server/src/presence/tests.rs: the_client_that_was_used_last | covered | pass | 5 |
| The client that was used last leaves | crates/mu-server/src/presence/tests.rs: the_client_that_was_used_last_leaves | covered | pass | 5 |
| A device that left | crates/mu-server/src/presence/tests.rs: a_device_that_left | covered | pass | 5 |
| A client with a wrong clock | crates/mu-server/src/presence/tests.rs: a_client_with_a_wrong_clock | covered | pass | 5 |
| The highest age | crates/mu-server/src/presence/tests.rs: the_highest_age | covered | pass | 5 |
| A paired device that names another one | crates/mu-server/tests/devices.rs: a_paired_device_cannot_name_another_one | covered | pass | 5 |
| One name on the host and on a paired device | crates/mu-server/tests/devices.rs: one_name_on_the_host_and_on_a_device | covered | pass | 5 |
| A pairing with a new name | crates/mu-server/tests/devices.rs: a_pairing_with_a_new_name_keeps_the_record | covered | pass | 5 |
| A bad device name | crates/mu-server/tests/presence.rs: a_bad_device_name_ends_the_call | covered | pass | 5 |
| Two devices | crates/mu-server/src/presence/tests.rs: a_position_only_goes_forward | covered | pass | 5 |
| A lower report of one device | crates/mu-server/src/presence/tests.rs: a_lower_report_of_one_device | covered | pass | 5 |
| A world that another client removed | crates/mu-server/src/presence/tests.rs: a_world_that_another_client_removed | covered | pass | 5 |
| An unknown current world | crates/mu-server/src/presence/tests.rs: an_unknown_current_world | covered | pass | 5 |
| The last event | crates/mu-server/src/presence/tests.rs: the_last_event_and_the_one_after_it | covered | pass | 5 |
| A position past the last event | crates/mu-server/src/presence/tests.rs: the_last_event_and_the_one_after_it | covered | pass | 5 |
| A report about another journal | crates/mu-server/src/presence/tests.rs: a_report_about_another_journal | covered | pass | 5 |
| The 257th stream | crates/mu-server/src/presence/tests.rs: the_257th_stream | covered | pass | 5 |
| A change | crates/mu-server/tests/presence.rs: a_change_reaches_a_reader | covered | pass | 5 |
| A record that went | crates/mu-server/tests/presence.rs: a_reader_learns_that_a_record_went | covered | pass | 5 |
| A slow reader | crates/mu-server/tests/presence.rs: a_slow_reader_gets_the_last_state | covered | pass | 5 |
| A caller with the scope read | crates/mu-server/tests/devices.rs: a_device_with_the_scope_read_reports_nothing | covered | pass | 5 |
| A restart | crates/mu-server/tests/presence.rs: the_presence_after_a_restart | covered | pass | 5 |
| A server that is killed | crates/mu-server/tests/presence.rs: the_presence_after_a_kill | covered | pass | 5 |
| No client yet | crates/mu-server/tests/presence.rs: no_client_makes_no_file | covered | pass | 5 |
| A journal in memory | crates/mu-server/tests/presence.rs: a_memory_journal_makes_no_file | partial | pass | 5 |
| A damaged file | crates/mu-server/tests/presence.rs: a_damaged_presence_file_keeps_its_bytes | covered | pass | 5 |
| A file of a later format | crates/mu-server/tests/presence.rs: a_presence_file_of_a_later_format | covered | pass | 5 |
| A restore of a backup | crates/mu-server/tests/presence.rs: a_restore_clears_the_positions | covered | pass | 5 |
| Another journal at the same path | crates/mu-server/tests/presence.rs: another_journal_at_the_same_path | covered | pass | 5 |
| An old copy of the journal file | crates/mu-server/tests/presence.rs: an_old_copy_of_the_journal | covered | pass | 5 |
| A rename | crates/mu-server/tests/presence.rs: a_renamed_world_keeps_its_positions | covered | pass | 5 |
| The current world of two devices | crates/mu-server/tests/presence.rs: a_renamed_world_is_still_the_current_one | covered | pass | 5 |
| A revoke of an attached device | crates/mu-server/tests/devices.rs: a_revoke_removes_the_record | covered | pass | 5 |
| A caller that leaves during the revoke | crates/mu-server/src/devices/api.rs: a_revoke_whose_caller_leaves | covered | pass | 5 |
| A device file that the server cannot read | crates/mu-server/tests/presence.rs: a_device_file_that_does_not_open_keeps_the_records | covered | pass | 5 |
| A pattern | crates/mu-cli/tests/presence.rs: forget_with_a_pattern | covered | pass | 5 |
| One character | crates/mu-cli/tests/presence.rs: forget_with_a_question_mark | covered | pass | 5 |
| Each record of the host | crates/mu-cli/tests/presence.rs: forget_each_client_of_the_host | covered | pass | 5 |
| No pattern and no flag | crates/mu-cli/tests/presence.rs: forget_needs_a_pattern_or_all | covered | pass | 5 |
| A pattern and the flag | crates/mu-cli/tests/presence.rs: forget_takes_no_pattern_with_all | covered | pass | 5 |
| A no | crates/mu-cli/tests/presence.rs: a_no_forgets_nothing | covered | pass | 5 |
| The end of stdin | crates/mu-cli/tests/presence.rs: the_end_of_stdin_forgets_nothing | covered | pass | 5 |
| A yes | crates/mu-cli/tests/presence.rs: a_yes_forgets_the_matches | covered | pass | 5 |
| An attached client | crates/mu-cli/tests/presence.rs: forget_of_an_attached_client | covered | pass | 5 |
| A paired device | crates/mu-cli/tests/presence.rs: forget_names_a_paired_device | covered | pass | 5 |
| An unknown name | crates/mu-cli/tests/presence.rs: forget_of_an_unknown_name | covered | pass | 5 |
| One match goes and one stays | crates/mu-cli/tests/presence.rs: one_match_goes_and_one_stays | covered | pass | 5 |
| A client that attaches during the question | crates/mu-cli/tests/presence.rs: a_client_attaches_during_the_question | covered | pass | 5 |
| Two clients | crates/mu-server/tests/presence.rs: the_metrics_of_the_presence | covered | pass | 5 |
| A client that stays | crates/mu-cli/tests/telemetry.rs: the_span_of_a_report_ends_early | covered | pass | 5 |
| Three reports | crates/mu-cli/tests/telemetry.rs: three_reports_make_one_span | covered | pass | 5 |
| A bad first report | crates/mu-cli/tests/telemetry.rs: a_bad_first_report_marks_its_span | covered | pass | 5 |
| A report in the export | crates/mu-cli/tests/telemetry.rs: a_report_leaves_no_trace_in_the_export | covered | pass | 5 |
| The mode of the terminal | crates/mu-cli/tests/client.rs: the_focus_report_at_the_start_and_at_exit | covered | pass | 5 |
| A window with no focus | crates/mu-cli/tests/presence.rs: a_window_with_no_focus_leaves_the_mark | covered | pass | 5 |
| A terminal that reports nothing | crates/mu-cli/tests/presence.rs: a_terminal_that_reports_nothing | covered | pass | 5 |
| A pane that is scrolled back | crates/mu-cli/tests/presence.rs: a_scrolled_pane_leaves_the_mark | covered | pass | 5 |
| A pane behind another one of its stack | crates/mu-cli/tests/presence.rs: a_pane_behind_another_one | covered | pass | 5 |
| Activity mark | crates/mu-tui/tests/app.rs: activity_mark | covered | pass | 5 |
| An anti-idle line gives no mark | crates/mu-tui/tests/app.rs: an_anti_idle_line_gives_no_mark | covered | pass | 5 |
| An anti-idle line in an output of all worlds gives no mark | crates/mu-tui/tests/app.rs: an_anti_idle_line_in_a_pane_of_all_the_worlds_gives_no_mark | covered | pass | 5 |
| The reply to an anti-idle line gives a mark | crates/mu-tui/tests/app.rs: the_reply_to_an_anti_idle_line_gives_a_mark | covered | pass | 5 |
| An anti-idle line keeps a mark | crates/mu-tui/tests/app.rs: an_anti_idle_line_keeps_a_mark | covered | pass | 5 |
| A hidden echo gives no mark | crates/mu-tui/tests/app.rs: a_hidden_echo_gives_no_mark | covered | pass | 5 |
| A second screen | crates/mu-cli/tests/presence.rs: a_second_screen_loses_the_mark | covered | pass | 5 |
| A client that starts again | crates/mu-cli/tests/presence.rs: a_client_that_starts_again | covered | pass | 5 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_clients_directory_that_turns_unlistable)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_new_binding_works_without_a_restart)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_bad_layer_after_a_reload)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_reload_across_a_server_restart)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_layout_table)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_reload_while_the_stream_is_down)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_file_that_cannot_be_read)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_focus_report_at_the_start_and_at_exit)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_number_of_seen_that_is_too_high)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_world_layouts_table)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_server_table)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_number_of_seen_below_0)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=not_toml)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=an_unknown_field_of_tabs)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=an_unknown_field)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=an_unknown_field_of_seen)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_defaults_of_seen)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=one_field_of_seen_for_one_device)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_three_new_fields)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_lowest_and_the_highest_number_of_seen)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test pairing --locked -E 'test(=a_list_shows_a_client_on_the_host)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test pairing --locked -E 'test(=a_list_with_no_device)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test pairing --locked -E 'test(=a_device_that_never_attached)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test pairing --locked -E 'test(=a_list_shows_a_connected_device)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test presence --locked -E 'test(=a_no_forgets_nothing)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test pairing --locked -E 'test(=one_name_gives_two_lines)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test presence --locked -E 'test(=a_client_attaches_during_the_question)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test presence --locked -E 'test(=a_client_that_starts_again)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test presence --locked -E 'test(=a_pane_behind_another_one)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test presence --locked -E 'test(=a_scrolled_pane_leaves_the_mark)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test presence --locked -E 'test(=a_second_screen_loses_the_mark)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test presence --locked -E 'test(=a_terminal_that_reports_nothing)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test presence --locked -E 'test(=a_window_with_no_focus_leaves_the_mark)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test presence --locked -E 'test(=a_yes_forgets_the_matches)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test presence --locked -E 'test(=forget_names_a_paired_device)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test presence --locked -E 'test(=forget_each_client_of_the_host)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test presence --locked -E 'test(=forget_needs_a_pattern_or_all)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test presence --locked -E 'test(=forget_takes_no_pattern_with_all)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test presence --locked -E 'test(=forget_of_an_unknown_name)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test presence --locked -E 'test(=forget_of_an_attached_client)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test presence --locked -E 'test(=the_end_of_stdin_forgets_nothing)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test presence --locked -E 'test(=one_match_goes_and_one_stays)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test presence --locked -E 'test(=forget_with_a_question_mark)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test presence --locked -E 'test(=forget_with_a_pattern)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=a_bad_first_report_marks_its_span)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=the_span_of_a_report_ends_early)'` (round 5)
- exit 0: `cargo nextest run -p mu-client --lib --locked -E 'test(/(^|::)a_new_world_goes_out_at_once$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-client --lib --locked -E 'test(/(^|::)many_lines_make_one_report$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=a_report_leaves_no_trace_in_the_export)'` (round 5)
- exit 0: `cargo nextest run -p mu-client --lib --locked -E 'test(/(^|::)nothing_goes_out_while_nothing_changes$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-client --lib --locked -E 'test(/(^|::)only_keys_wait_ten_seconds$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test drive --locked -E 'test(=a_core_reports_again_after_a_loss)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test presence --locked -E 'test(=a_client_that_nobody_uses)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test remote --locked -E 'test(=a_client_with_the_scope_read_clears_nothing)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test presence --locked -E 'test(=a_clock_that_goes_back)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test presence --locked -E 'test(=a_layout_with_no_line_of_the_disconnect)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test presence --locked -E 'test(=a_line_that_no_output_shows)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test presence --locked -E 'test(=a_pane_that_is_scrolled_back)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test presence --locked -E 'test(=a_position_stops_before_an_unseen_line)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test presence --locked -E 'test(=a_position_of_the_person_between_two_unseen_lines)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=three_reports_make_one_span)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test presence --locked -E 'test(=a_reload_that_turns_a_rule_off)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test presence --locked -E 'test(=a_prompt_and_an_output_of_all_worlds)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test presence --locked -E 'test(=a_tab_of_a_stream)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test presence --locked -E 'test(=a_tab_of_persons)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test presence --locked -E 'test(=a_typed_text_moves_no_position)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test presence --locked -E 'test(=both_rules_are_off)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test presence --locked -E 'test(=a_window_with_no_focus)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test presence --locked -E 'test(=a_visible_pane)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test presence --locked -E 'test(=each_line_is_seen)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_core_that_starts_with_positions)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_custom_event_that_an_output_shows_marks)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_custom_event_that_no_output_shows_does_not_mark)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_disconnect_of_a_world_that_was_not_connected_does_not_mark)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_disconnect_that_the_person_saw_elsewhere)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_failed_attempt_to_reconnect_does_not_mark)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_line_after_an_old_copy_of_the_journal)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_line_during_a_visit_that_nobody_saw)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_line_that_no_output_shows_does_not_mark)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_line_of_a_quiet_and_a_loud_stream_marks)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_line_that_a_visible_output_of_all_worlds_shows)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_line_that_only_an_output_of_all_worlds_shows_marks)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_lost_connection_marks)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_lost_connection_after_a_list_older_than_a_connect_marks)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_lost_connection_that_no_output_shows_marks)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_prompt_that_no_output_shows_does_not_mark)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_prompt_with_text_marks)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_shown_line_marks)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_prompt_that_only_an_output_of_all_worlds_shows_does_not_mark)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_shown_line_of_a_quiet_stream_does_not_mark)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_visit_reports_no_hidden_line)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_shown_line_of_another_stream_marks)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_text_that_came_back_keeps_its_mark)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_world_that_comes_back_to_the_list_keeps_its_mark)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_world_that_left_the_list)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=another_journal_clears_the_positions)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=one_of_two_lines)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=positions_between_two_lines_of_the_load)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=the_echo_of_a_script_marks)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=positions_that_come_before_the_journal)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=the_person_read_the_line_elsewhere)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)a_position_only_goes_forward$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)a_device_that_left$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)a_lower_report_of_one_device$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)a_client_with_a_wrong_clock$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)a_revoke_whose_caller_leaves$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)a_world_that_another_client_removed$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)a_report_about_another_journal$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)an_unknown_current_world$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)no_device_can_manage_devices$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)the_257th_stream$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)each_call_has_the_scope_of_the_spec$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)the_client_that_was_used_last_leaves$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)the_client_that_was_used_last$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)the_highest_age$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)the_last_event_and_the_one_after_it$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)the_unix_socket_can_list_devices$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)two_clients_of_one_device$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --test devices --locked -E 'test(=a_device_with_the_scope_read_reports_nothing)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --test devices --locked -E 'test(=a_paired_device_cannot_name_another_one)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --test devices --locked -E 'test(=a_revoke_removes_the_record)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --test devices --locked -E 'test(=a_pairing_with_a_new_name_keeps_the_record)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --test devices --locked -E 'test(=one_name_on_the_host_and_on_a_device)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=a_bad_device_name_ends_the_call)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=a_client_that_only_reads)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=a_damaged_presence_file_keeps_its_bytes)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=a_device_file_that_does_not_open_keeps_the_records)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=a_change_reaches_a_reader)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=a_memory_journal_makes_no_file)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=a_client_attaches_and_leaves)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=a_presence_file_of_a_later_format)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=a_renamed_world_is_still_the_current_one)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=a_reader_learns_that_a_record_went)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=a_renamed_world_keeps_its_positions)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=a_report_leaves_no_trace_in_the_log)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=an_old_copy_of_the_journal)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=another_journal_at_the_same_path)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=a_restore_clears_the_positions)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=no_client_makes_no_file)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=a_slow_reader_gets_the_last_state)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=the_metrics_of_the_presence)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=the_presence_after_a_kill)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_hidden_echo_gives_no_mark)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=activity_mark)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_anti_idle_line_gives_no_mark)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=the_presence_after_a_restart)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --test store --locked -E 'test(=a_rename_calls_back_before_the_new_world_is_there)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_anti_idle_line_in_a_pane_of_all_the_worlds_gives_no_mark)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_anti_idle_line_keeps_a_mark)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_reply_to_an_anti_idle_line_gives_a_mark)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test screen --locked -E 'test(=the_focus_report_goes_on_and_off)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)a_pairing_during_a_revoke_keeps_its_record$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_pane_beside_the_search_view)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_pane_under_the_search_view)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)a_locked_file_does_not_hold_up_the_stop$/)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=an_answer_of_the_terminal_is_no_use)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --test devices --locked -E 'test(=a_new_name_reaches_an_open_reader)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test pairing --locked` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test presence --test client --locked -E 'binary(presence) or test(the_focus_report_at_the_start_and_at_exit)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test presence --test pairing --locked` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test remote --test client --locked` (round 5)
- exit 0: `cargo nextest run -p mu-cli -p mu-server --test telemetry --test presence --locked` (round 5)
- exit 0: `cargo nextest run -p mu-client -p mu-model --locked -E 'test(/presence/) or binary(drive)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test presence --locked` (round 5)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked` (round 5)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/access/)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/presence/)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --lib --test devices --locked` (round 5)
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/presence/) or binary(presence)'` (round 5)
- exit 0: `cargo nextest run -p mu-server --test presence --locked` (round 5)
- exit 0: `cargo nextest run -p mu-server --test presence --test store --locked` (round 5)
- exit 0: `cargo nextest run -p mu-tui --locked` (round 5)
- exit 0: `mise run check` (round 5)
- exit 0: `mise run docs:check` (round 5)
- exit 0: `openspec validate presence --strict` (round 5)
- exit 0: `pnpm --dir docs model:check` (round 5)
- exit 0: `PR_TITLE="feat: share what you saw between your clients" mise run lint:change-note` (round 5)

## Dropped

None.

## Lens notes

- verify: Each read check of the tasks 7.1 to 7.7 holds: the named document makes the statement at head.
- verify: apply.json lists no open task.
- verify: This batch read the code of the access check, the handlers of the presence and of the devices, the state of the presence and the registry. The code and the tests of the other requirements belong to the other batches.
- verify: The attach of a client takes the lock of the registry under the lock of the presence. A revoke gives the lock of the registry back before it takes the one of the presence, so the two cannot block each other.
- verify: This batch compared only D11 with the code, and D11 holds. The other decisions, the invariants and the tests of other requirements belong to the other batches.
- verify: apply.json lists no open task.
- verify: The limit of one report each second holds inside one call. After a broken call, the first report of the next call goes out after the wait of the backoff, which starts at 100 milliseconds. The requirement `The core goes on with no presence` asks for these waits, so this lowers no grade.
- verify: The reports also stop after `NotAccepted`, although D9 says that each other end opens the call again. The requirement `A device that the server does not accept stops its tries` of openspec/specs/client-connection/spec.md asks for this end, so it is no finding. D9 can name it.
- verify: The flag of ver-2 also survives a Reset to another journal: a world that left the list with news and came back stays marked although the new journal holds none of its lines. The repair of ver-2 covers this case too.
- verify: All 29 tasks of apply.json are done, and each verification run passed. Batch 1 owns the read checks of tasks.md.
- verify: This batch read the core in crates/mu-model, the tests unseen.rs and presence.rs and their rig. The server, the verbs, the terminal client and the read checks of tasks.md belong to the other batches.
- verify: unlisted-edge: a world leaves the list and comes back, and then a Reset replays the journal. Sight::forget dropped the last visit, so a line that a visit cleared and that no pane showed gives the mark again.
- verify: This batch read the code and the tests of its one requirement. The other batches grade the rest of the change, and batch 1 reads the read checks of tasks.md.
- verify: The delta removes only the sentence that the server keeps no state about a client. The generic watch of events.rs keeps the waits and the new open after a gap.
- verify: The order of the names is in the code (devices.sort_by in crates/mu-server/src/devices/api.rs), and no test of mu device list has two different names in a given order. No scenario asks for it.
- verify: In one_name_gives_two_lines, the second wait of the helper left ends at once, because the paired laptop is a record that is not attached. The assertion reads only the name and the scope, so the test cannot fail or pass wrongly for this reason.
- verify: unlisted-edge: While the server cannot read the device file, `WatchPresence` leaves out the records of the paired devices (`named` in crates/mu-server/src/presence/api.rs), and the comment of `WatchPresenceResponse.records` in portal.proto says so. The spec asks for each record and also for the name in each record, and D3 takes the name from that file, so the spec gives no result for this input. `## Not covered` of design.md could name it.
- verify: unlisted-edge: A client that reports the old id while a rename runs gets no current world, because the rename took the world out of the engine before `Presence::rename` runs. The next report of the client repairs it. `## Not covered` names only the positions for this moment.
- verify: No test reports a stream with a bad name. `report_of` in crates/mu-server/src/presence/api.rs drops it, as the requirement states, and no scenario asks for a test.
- verify: `a_rename_whose_caller_leaves` aborts the caller after the new character file exists. This reviewer could not show that the server sees the abort before the rename ends, so the test may also pass if the handler moved the presence itself. No scenario depends on it.
- verify: `an_old_copy_of_the_journal` proves the result, and not the order of the check and the start of the worlds. crates/mu-server/src/serve.rs opens the presence before `Portal::start`.
- verify: The row R-29 of prior.json does not hold at this head: a_revoke_whose_caller_leaves now holds the connection open, polls the revoke one time, drops it, and reads the records.
- verify: unlisted-edge: two runs of mu device forget name the same record. The run that comes second prints no line for it and exits with status 0, because the record is gone already.
- verify: a_bad_first_report_marks_its_span drops the retrying client when the first span reaches the collector. A retry can be in flight at that moment, and a handler that the web server drops before it reads the report would give a span with no status. The client sends the first report together with the head of the call, so no order that fails was found by reading.
- verify: a_report_leaves_no_trace_in_the_export waits for the event 4711 and not for all 4800 lines. A line count of exactly 4711 at the stop would fail it, but the report waits about a second after that event, so no realistic order was found.
- verify: A refused ReportPresence of a paired device with the scope read writes the warning of the access check, which names the device. The existing telemetry requirement for refused calls asks for that line, so it is not counted as a log line of the presence.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/terminal-client/spec.md","Scenario: A client that starts again"],"the top row shows `beta/bryn` with no `*` after the load"] | resolved | resolved in round 3 from fixed 8ace6ff77a99f602b310e80fc7fe505e20f4804c | 1 |  |  | A position of the person clears only the entries that exist when it comes. The watch and the event stream open at the same time, so the first positions can come before the journal is loaded. No decision applies them to a line that loads later, and the server sends an unchanged position only one time. |
| R-2 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-model/spec.md","Scenario: A restored journal"],"the next report holds the new id and the position 5"] | resolved | resolved in round 3 from fixed 8ace6ff77a99f602b310e80fc7fe505e20f4804c | 1 |  |  | The requirement map gives D6 and D9 for the drop of the positions in the core, but D6 states only the drop in the server and D9 names no journal. With D7 as written, the core still holds 100 after a new journal, so it never reports the position 5. |
| R-3 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/device-presence/spec.md","Scenario: A new id with old positions"],"the position 50 for a world `alpha/ann` that was removed"] | resolved | resolved in round 3 from fixed 8ace6ff77a99f602b310e80fc7fe505e20f4804c | 1 |  |  | D6 and the scenario rename a world to the id of a removed world with a read position. The server refuses that rename while the journal holds an event of the removed world, so with a journal file and a real read position the rename does not happen and the THEN does not hold. |
| R-4 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D3: The key of a record"],"`revoke_device` removes the record after `Registry::revoke` ended the connections, so no report comes after it."] | resolved | resolved in round 3 from fixed 8ace6ff77a99f602b310e80fc7fe505e20f4804c | 1 |  |  | I6 breaks when the caller of a revoke goes away. The key is gone at the first poll, the record goes only after the connections ended, and a dropped handler never reaches that step. A second revoke finds no device, so the record stays until a restart. |
| R-5 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/client-model/spec.md","Requirement: The core reports its presence"],"IF only the time of the last use changed, THEN it SHALL wait 10 seconds from the report before. It SHALL send nothing while nothing changes."] | resolved | resolved in round 3 from fixed 8ace6ff77a99f602b310e80fc7fe505e20f4804c | 1 |  |  | The scenario of the keys ends at 9 seconds with no report. A core that never sends a new time of the last use passes it, and no scenario or named test shows the silence while nothing changes, although the age grows all the time. |
| R-6 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/client-model/spec.md","Requirement: Another journal clears the positions"],"SHALL ignore each position of the person that belongs to another journal than its lines."] | resolved | resolved in round 3 from fixed 8ace6ff77a99f602b310e80fc7fe505e20f4804c | 1 |  |  | The presence watch and the event stream are independent, so the whole first message can reach the core before the Reset that gives the journal id. The core then ignores its positions, later messages hold only changes, and the marks stay. The planned test feeds only the good order. |
| R-7 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/device-presence/spec.md","Requirement: The positions belong to one journal"],"**WHEN** the server starts with a copy of the same journal whose last event has the number 60"] | resolved | resolved in round 3 from fixed 8ace6ff77a99f602b310e80fc7fe505e20f4804c | 1 |  | severity? blocker 0.64 | The drop at the start is tested only with 100 against 60. No test has a position equal to the last event or one past it. The design also does not put the check before Portal::start, whose sessions can append events first, so a stale position 61 could survive and hide a new line 61. |
| R-8 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/device-presence/spec.md","Requirement: A renamed world keeps its positions"],"A record whose current world has the old id SHALL get the new id."] | resolved | resolved in round 3 from fixed 8ace6ff77a99f602b310e80fc7fe505e20f4804c | 1 |  |  | The spec moves the current world of a record at a rename. D6 moves only the rows of the positions, D1 also keeps a current world for each open client, and no scenario or named test reads the current world after a rename. |
| R-9 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/device-presence/spec.md","Requirement: The server ignores a position that it cannot use"],"IF the current world of a report is unknown, THEN the record SHALL hold no current world."] | resolved | resolved in round 3 from fixed 8ace6ff77a99f602b310e80fc7fe505e20f4804c | 1 |  |  | No scenario and no named test reports an unknown current world. The scenario of the removed world reports only positions, so a server that stores the unknown id passes each planned test. |
| R-10 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/device-presence/spec.md","Requirement: The clock of the server gives the time of the last use"],"The server SHALL subtract the age from its own clock."] | resolved | resolved in round 3 from fixed 8ace6ff77a99f602b310e80fc7fe505e20f4804c | 1 |  |  | The age comes from the client, and the server subtracts it from its clock. No rule or test covers an age larger than the clock, an age of 0, or a client clock that went back, so the subtraction can overflow or give a time in the future. |
| R-11 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/telemetry/spec.md","Requirement: The span of a report ends early"],"IF the first report is bad, THEN the span SHALL have the status `error`. A later report SHALL make no span."] | resolved | resolved in round 3 from fixed 8ace6ff77a99f602b310e80fc7fe505e20f4804c | 1 |  |  | Two rules of the span have no scenario and no named test: the status error after a bad first report, and no span for a later report. The one scenario of the requirement sends one good report. The span ends early, so the usual path of `traced` does not give the status by itself. |
| R-12 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/telemetry/spec.md","Requirement: The telemetry holds no presence"],"reports the current world `alpha/aria` and the position 4711, and the server stops"] | resolved | resolved in round 3 from fixed 8ace6ff77a99f602b310e80fc7fe505e20f4804c | 1 |  |  | The position 4711 is past the last event of a small test journal, so the server drops it. The test then never sends a kept position through the raise, the write of the file and the watch, and a log line there would pass. |
| R-13 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/device-presence/spec.md","Requirement: The presence survives a restart"],"It SHALL write a change within one second, and at its stop."] | resolved | resolved in round 3 from fixed 8ace6ff77a99f602b310e80fc7fe505e20f4804c | 1 |  |  | The write within one second has no named test on a running server. The restart scenario stops the server, and the stop writes too, so a server that writes only at its stop passes it. |
| R-14 | 1 | 3 | should-fix | deviates-design | unmet-requirement | ["artifact",["design.md","D5: The file"],"with a `Kind` of its own: the `application_id` is the bytes `mupr`"] | resolved | resolved in round 3 from fixed 8ace6ff77a99f602b310e80fc7fe505e20f4804c | 1 |  | scope? in-change 0.83 | D5 gives the presence file the application_id `mupr`, which the pairing file of mu-remote already has. Each kind of private file has its own id, so the server cannot tell a pairing file from a presence file. |
| R-15 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","D5: The file"],"The file is `<journal>.presence`, beside `<journal>.devices`."] | resolved | resolved in round 3 from fixed 8ace6ff77a99f602b310e80fc7fe505e20f4804c | 1 |  | severity? suggestion 0.63 | `<journal>.presence` is built the same way `device_file` builds `<journal>.devices`, and the design names no helper to reuse, so the plan leads to a second builder of a file beside the journal. |
| R-16 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","8. Reviews and checks"],"- [ ] 8.2 Run /sb-agent-skills:suite-review on the branch, and fix or triage each blocker and major finding."] | resolved | resolved in round 4 from fixed e287e02e63f77da5864b2340a13c3fc64217f462 | 3 |  |  | ver-1.1: Task 8.2 is not done. It is the suite review of the branch, so the exception for this review and the archive does not cover it. openspec/config.yaml puts that review after this one passes, so the task cannot be done before this review.; ver-8.2: Task 8.2 is not done: '8.2 Run /sb-agent-skills:suite-review on the branch, and fix or triage each blocker and major finding.' Its command mise run check passed in the verification runs, so only the suite review is left. The operation guidance of the project puts that review after this one. |
| R-17 | 3 | 4 | blocker | in-change | wrong-behaviour | ["path","crates/mu-tui/src/view.rs",1063] | resolved | resolved in round 4 from fixed 24f17e55c9f6a1dba3c504920854df0847b5dc67 | 3 |  | severity? should-fix 0.80 | An output pane that the open search view covers still counts as visible. `draw_output` adds it to `at_newest`, and `draw_modal` then clears the same cells and draws the search view over them. Nothing removes the pane from the list, so `tell_shown` gives it to the core. A line that comes while the person reads the search view counts as seen, and its mark goes on each other client. D10 says that such a pane is not drawn. |
| R-18 | 3 | 4 | blocker | in-change | false-test | ["path","crates/mu-cli/tests/presence.rs",177] | resolved | resolved in round 4 from fixed 0d995e59fcf9346fb6c846663708ddff1d0a2be7 | 3 |  |  | `a_scrolled_pane_leaves_the_mark` waits until the terminal shows the older page, but the next step needs the core of `desk` to have the new list of panes. The client writes the frame first and calls `tell_shown` after it, and the driver feeds the core on another thread. Failing order: the frame reaches the terminal, the thread of the loop is preempted, the test sends `hello`, the driver gives that line to the core with the old list, the line of `main` counts as seen, and then `tell_shown` runs. The position is then not below `seq`, with correct code. |
| R-19 | 3 | 4 | blocker | in-change | false-test | ["path","crates/mu-cli/tests/presence.rs",58] | resolved | resolved in round 4 from fixed 0d995e59fcf9346fb6c846663708ddff1d0a2be7 | 3 |  |  | The helper `two_screens` waits until the top row of `laptop` shows `[beta/bryn]`, but its callers need the core of `laptop` to no longer have the pane of `alpha/aria` in its list. That list changes in `tell_shown`, after the frame is on the terminal. Failing order: the frame of `laptop` reaches the terminal, its loop thread is preempted, the test types into `desk` and sends a line to `alpha/aria`, and the driver of `laptop` gives the line to the core with the old list. `laptop` then reports the line as seen, so `alpha/aria*` never shows, with correct code. |
| R-20 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","8. Reviews and checks"],"8.2 Run /sb-agent-skills:suite-review on the branch, and fix or triage each blocker and major finding."] | resolved | resolved in round 4 from fixed e287e02e63f77da5864b2340a13c3fc64217f462 | 3 |  |  | ver-2.1: Task 8.2 is not done: the suite review of the branch has no result yet. The operation guidance of apply.json puts it after this review passes, so its place in the order is the only reason that it is open.; ver-4.1: Task 8.2 is not done: the suite review of the branch has no recorded end. It is no proof task, and its step is neither this review nor the archive. |
| R-21 | 3 | 4 | blocker | deviates-design | unmet-requirement | ["path","crates/mu-model/src/state/sight.rs",70] | resolved | resolved in round 4 from fixed b7548aa1026ea11220ccf2ff818f0e9dbdbf2d24 | 3 |  | scope? in-change 0.82; severity? should-fix 0.72 | After a position of the person covers only a part of an entry, the core takes the next number as its first unseen event, although no unseen line has that number. The reported position is then lower than the requirement states, so a line that this client showed stays uncovered. |
| R-22 | 3 | 4 | blocker | in-change | false-test | ["path","crates/mu-cli/tests/pairing.rs",671] | resolved | resolved in round 4 from fixed 5b47d816ba472b180177e3b702c180b546cf8e25 | 3 |  |  | The new column of the current world moved the key hash of mu device list from index 4 to index 5. The test one_key_for_two_servers still compares index 4, which is now the current world. Laptop never attached on either server, so it compares `-` with `-` and passes also when the two servers show different hashes. No other test compares the hash of two lists. |
| R-23 | 3 | 4 | blocker | in-change | false-test | ["path","crates/mu-server/tests/devices.rs",1101] | resolved | resolved in round 4 from fixed 0d995e59fcf9346fb6c846663708ddff1d0a2be7 | 3 |  |  | a_revoke_whose_caller_leaves still passes when revoke_device awaits the two steps inline with no tokio::spawn. The test does not hold the connection open. All tasks share one thread, and the connection task ends in the same run of the scheduler that removed the device. So remove_device runs before the test sees the device gone and aborts the caller. The abort then needs a RST_STREAM over the socket, which comes later still. The inline handler gives the same result, so the GIVEN 'its connection needs a moment to end' never holds. |
| R-24 | 3 | 4 | blocker | in-change | false-test | ["path","crates/mu-cli/tests/telemetry.rs",1536] | resolved | resolved in round 4 from fixed 0d995e59fcf9346fb6c846663708ddff1d0a2be7 | 3 |  |  | `the_span_of_a_report_ends_early` waits only until `ListDevices` shows the record as attached. The next step needs the ended span of the report, which `traced` holds and not the presence state. The server runs on a runtime with several threads. Order that fails with correct code: worker A attaches the client and releases the lock of the presence, and the OS pauses it before `traced` drops the span. Worker B answers `ListDevices`, the test calls `Send`, and the span of `Send` starts. Worker A then goes on and ends the span of the report, so its end is after the start of `Send` and the assertion fails. |
| R-25 | 3 | 4 | should-fix | in-change | false-test | ["path","crates/mu-server/tests/devices.rs",1029] | resolved | resolved in round 4 from fixed 0d995e59fcf9346fb6c846663708ddff1d0a2be7 | 3 |  |  | The test of the scenario `A caller with the scope read` never checks that the device with the scope `read` gets the positions of the person. It reads the device's own stream only for the record `desk`, and it checks the positions on a second reader on the Unix socket. A server that leaves the positions out for a `read` caller passes each test. |
| R-26 | 3 | 4 | should-fix | in-change | wrong-behaviour | ["path","crates/mu-server/src/service.rs",1749] | resolved | resolved in round 4 from fixed aff267946a8c05dfa97ec2033d694ad2de8557e7 | 3 |  |  | A rename can lower a position of the person that a client just reported for the new id, against I1. The store puts the renamed world into the engine, which connects it with `autoconnect`, and then deletes the old password item, which can be a call of the 1Password program. The presence moves only after that. In between, a client can see a new line and report it for the new id. `Presence::rename` then drops that row as an old one and puts the lower position of the old id there. The client does not report the number again in the same call, so a client that starts later shows `*` for lines that the person saw. |
| R-27 | 3 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A read position stops before an unseen line"] | fixed | 5d887dc7724f0410b71c1eb19ee15c61c61c423e | 5 |  |  | the requirement 'A read position stops before an unseen line' is PARTIAL: Each of the four scenarios holds and has a test. The sentence breaks on one input: "The core SHALL report, for each stream of a seen line, the number of the last event before the first unseen line of that stream." With the layout of the first scenario, the lines 10 and 20 come in combat and main and stay hidden, and line 15 in main is visible. Then the position 10 of the person for main comes. The first unseen line of main is now 20, so the position is 19. The core reports 10, because Entry::cover sets the first unseen event to 11, a number that no unseen line has. Line 15 stays uncovered, so another client whose layout does not show line 20 keeps the mark for a line that the person saw. D7 of design.md states this shortcut, but neither the requirement nor Not covered does. The spec or the code must change. |
| R-28 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"WatchPresence gives the records and the positions"] | resolved | resolved in round 4 from fixed 0d995e59fcf9346fb6c846663708ddff1d0a2be7 | 3 |  |  | the requirement 'WatchPresence gives the records and the positions' is PARTIAL: The code does what the requirement states. The scenario `A caller with the scope read` says that the device gets the positions of the person, and no test reads a position on the stream of a device with the scope `read`. `a_device_with_the_scope_read_reports_nothing` reads only the record `desk` there, and reads the positions on the Unix socket. See ver-1. The other three scenarios have a full test. |
| R-29 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A revoke removes the record of the device"] | resolved | resolved in round 4 from fixed 0d995e59fcf9346fb6c846663708ddff1d0a2be7 | 3 |  |  | the requirement 'A revoke removes the record of the device' is PARTIAL: The code holds for the whole sentence and each scenario. The scenario 'A caller that leaves during the revoke' has no test that fails without its behavior: a_revoke_whose_caller_leaves aborts the caller only after the server removed the record, so it also passes with no task of its own for the revoke (ver-1). |
| R-30 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The client reads the focus of its window"] | resolved | resolved in round 4 from fixed 0d995e59fcf9346fb6c846663708ddff1d0a2be7 | 3 |  |  | the requirement 'The client reads the focus of its window' is PARTIAL: The code holds. The scenario `The mode of the terminal` has no test that fails without its behavior: `the_focus_report_goes_on_and_off` calls `report_focus` itself, and the tests of the built client send the focus bytes without a check that the client asked for them. If the call at `crates/mu-tui/src/run.rs:130` goes, each test still passes and no terminal reports its focus. Add a test like `bracketed_paste_at_the_start_and_at_exit` of `crates/mu-cli/tests/client.rs` that reads `ESC [ ? 1004 h` after the start and `ESC [ ? 1004 l` after the quit. |
| R-31 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"Only a drawn pane at its newest row counts"] | resolved | resolved in round 4 from fixed 24f17e55c9f6a1dba3c504920854df0847b5dc67 | 3 |  |  | the requirement 'Only a drawn pane at its newest row counts' is PARTIAL: Both scenarios hold and have tests. The code breaks the sentence "The client SHALL count a pane as visible for the read positions only if the last frame drew the pane". Input: the search view is open over the pane of `alpha/aria`, and the game sends a line. The pane is not on the screen, and D10 says that it is not drawn, but the client counts it as visible and reports the line as seen. See ver-1. |
| R-32 | 5 | 5 | blocker | in-change | wrong-behaviour | ["path","crates/mu-model/src/server.rs",166] | fixed | 5d887dc7724f0410b71c1eb19ee15c61c61c423e | 5 |  | severity? should-fix 0.67 | A position that an unseen line held back stays too low after another client showed that line, unless the pane counts as visible at that moment. Input, with the layout of the scenario `An older line in a hidden output`: line 10 in combat and main is hidden, and line 11 in main is seen, so the core reports 9 for main. The window then loses the focus, or the person goes to another world, or the idle time ends. The position 10 of the person for combat comes from another client. No line of main is unseen now, so the position must be 11. `Sight::learn` removes the unseen number but moves no position, and `State::look` returns early, so the core still reports 9. Line 11 keeps its mark on each other client although the person saw it here. |
| R-33 | 5 | 5 | blocker | deviates-design | wrong-behaviour | ["path","crates/mu-model/src/state/sight.rs",307] | fixed | b519caafc26ab472092733e716bcf579cb04cd00 | 5 |  | scope? in-change 0.63; severity? should-fix 0.72 | A world that left the list with a mark and came back keeps the mark after the person read each of its lines on another client. `Sight::forget` turns the unseen news into the flag `keeps_mark`, which only a visit clears. Input: line 10 of `beta/bryn` in main gives the mark, one list has no `beta/bryn`, the next one has it again, and the position 10 of the person for main comes. The snapshot still marks `beta/bryn`. The requirement keeps the mark only for a text that came back. D7 states this behavior, but neither the requirement nor `## Not covered` does. |
| R-34 | 5 | 5 | blocker | in-change | false-test | ["path","crates/mu-server/tests/presence.rs",494] | fixed | 7d41868e4bdde054d7c7f112a57333c61352cf6b | 5 |  |  | `a_memory_journal_makes_no_file` cannot fail when a server with a journal in memory makes a presence file. The choice between a file and memory is in `crates/mu-cli/src/server.rs`: only the arm of a journal file calls `presence_file`. The test runs none of that code. It gives `presence_file(None)` itself, and that call alone keeps the file away. With the same memory journal and a path, as in `the_presence_after_a_restart`, the server does make the file. No test of `mu-cli` reads or names a `.presence` file, so a default path in the memory arm passes each test. The removal of line 444, after which the program keeps no presence over a restart, also passes each test. |
| R-35 | 5 | 5 | should-fix | in-change | false-test | ["path","crates/mu-client/src/presence.rs",264] | fixed | d1bd9bdb814fd5283b8de1c5c79430f9fe33525f | 5 |  |  | `only_keys_wait_ten_seconds` makes all 500 changes of the last use at the moment of the first report, and no time passes between them. The scenario has a key each second for 9 seconds, and a report when the report before is 10 seconds old. Code that waits 10 seconds from the last key, `Instant::now() + USE_WAIT` in the place of `sent + USE_WAIT`, gives the same 10 seconds in this test. That code never reports while a person types, and no test fails. |
| R-36 | 5 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The position of the person clears the mark"] | fixed | b519caafc26ab472092733e716bcf579cb04cd00 | 5 |  |  | the requirement 'The position of the person clears the mark' is PARTIAL: Each of the six scenarios holds and has a test. The sentence breaks on one input: "WHEN the read position of the person covers each line and each lost connection that gave a world its mark, the core SHALL remove the mark." Line 10 of beta/bryn gives the mark, the world leaves the list and comes back, and the position 10 of the person comes. The snapshot still marks beta/bryn until a visit. D7 states this, but neither the requirement nor Not covered does, so the spec or the code must change. See ver-2. |
| R-37 | 5 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The core reports its presence"] | fixed | d1bd9bdb814fd5283b8de1c5c79430f9fe33525f | 5 |  |  | the requirement 'The core reports its presence' is PARTIAL: The code holds for the whole sentence and each scenario. The scenario `Only keys` has no test that fails when the wait counts from the last key and not from the report before: `only_keys_wait_ten_seconds` makes each change at the moment of the first report, so both give 10 seconds. Only the test must change. See ver-3. |
| R-38 | 5 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The presence survives a restart"] | fixed | 7d41868e4bdde054d7c7f112a57333c61352cf6b | 5 |  |  | the requirement 'The presence survives a restart' is PARTIAL: The code does what the requirement states. The tests do not prove the scenario `A journal in memory`: its test gives `presence_file(None)` itself, so it passes also if a server with a journal in memory gets a path for the file. That choice, and the name `<journal>.presence`, are in crates/mu-cli/src/server.rs lines 442 to 451, and no test covers those lines. The other three scenarios have a full test on a server that gets its path from the test. A test of the built `mu server` with each kind of journal closes the gap, see ver-1. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .changes/unreleased/Added-20261223-161013.279.yaml | b65aefae674325fb66ce0c10fed5b61e6170b6f0 | sha256:c5e80407d57576982ecb6059277c08e5e34a9d9b8be9842f2ed43c9727be2848 |
| .changes/unreleased/Added-20261223-161013.286.yaml | 060574c05c81773090005cc2e485076b1930dcba | sha256:13b97e71bb1e93612decbd92a71aa45a68db369f28516c57485fd23bad81ec0c |
| .changes/unreleased/Changed-20261223-161013.293.yaml | 794e7ba5fdaad7454c81accebb5fa6da53a945ed | sha256:2f6b2c5ec71821f9996843a6666967afcbeb8831173e714d9c629423e7d7c180 |
| .claude/rules/columns-by-name.md | fa0e79ba395fd563718b36c895a5ce6dbb021251 | sha256:28440b6750b358de342013b152dce83bbccb607e4d4ae72c491ea3139613d5c8 |
| architecture/model.c4 | 8d513c0dcce3d4827d42144c5fec5004ad3db3c6 | sha256:16874253a68fe8544d9932b8a8b3fb440d2192394e36569eeb590fe7d70a4951 |
| architecture/target-views.c4 | f4b6f830e0cfcc61471389d392ff1590222ff933 | sha256:37a6e20850c49d7f7de13502bd2b28d616b1724293431e760af4bee064ec452f |
| architecture/target.c4 | 14d924c426d28e7bad4df04fce25d9ecf4349cfd | sha256:4aaca0d17150f4b2d88d3d8b6f9c278d4c3f091562ea7d552ec4815e00cb1537 |
| crates/mu-cli/src/config_verb.rs | 0d791c301cc9d3ba7bf5ef2b2d9d4c3cc019420c | sha256:30d1277545e9850afb70755c574a069bd1347a9b5105e196ad02311bf80ff52e |
| crates/mu-cli/src/device_verb.rs | 816613d7da1e7426f11e166a1acd5e96cc244041 | sha256:a08099e6e253f3849c24ff480f7fd866df8db9f3db2c9d2089b6a261a1e1194b |
| crates/mu-cli/src/lib.rs | e93dc374ec9a976c3d49a6407b80708baa5aa71e | sha256:9134e93a1aa628056c7726477934ffc18d5de6bbdbb32698f309d9d40ff6e098 |
| crates/mu-cli/src/pair_verb.rs | 445c7d9496219f7fa0c6a5489c42fdb4c34d6b30 | sha256:8a4a7c23b3718ab19a5bc7248a4eee31535b0f0bda84baac624793d1c47930e9 |
| crates/mu-cli/src/question.rs | ded2639b95dd285fa33d7dc0b6633706c3a0f450 | sha256:1b28d09d85c8ad31d607239377e0bb7facedf7a383c5772af9ca5472a78b05a4 |
| crates/mu-cli/src/server.rs | 9c88c7f99ddbba4c7f346f93f100c1c00ed6e5f6 | sha256:75696aab877258f30dba3bdfb075f13ad686dfc26e84047c981bfbe7887545fc |
| crates/mu-cli/tests/client.rs | 36e21c53a8d3d056e91f59e679a1f91532be8398 | sha256:567e7ccb33f54dd934c5f2666e7970d1ee39081ebbb24790d6610b157ee5d877 |
| crates/mu-cli/tests/config_store.rs | a169946afb965a874b0956c1c937d8c699d8cb45 | sha256:f63cc0a63293c0befc99f9fbceeccfc41d61362fbb83c1dc7a6fe2e858738fff |
| crates/mu-cli/tests/pairing.rs | 03a75867036d3a493f6e112ca7d7c70100cbc1ba | sha256:346b5a3275063fdd07536c15d5efa3eb31dc627463709c3e35b8a81be89f3877 |
| crates/mu-cli/tests/presence.rs | b832b6231238f2305024500a02bd6080c5325cff | sha256:a0af1f9cf577bb02c498d34b70c9bda63776e9abcd3614c481013d7ebc4d163f |
| crates/mu-cli/tests/remote.rs | b7a97586e91020d7a1bcecd699280650fbef1ea1 | sha256:474e26aa7130b6c59eb3080c484f3053a0d59fd1af84e1fa6bdf8a886989eac1 |
| crates/mu-cli/tests/server_control.rs | 0aee3e792387a6fe834587fc7ee995f0e846e7c5 | sha256:2c8af2c755fb7bd0182f641ff46a742f3e40c14edfb3e3cbc7c81641c6f41598 |
| crates/mu-cli/tests/source_rules.rs | 9919ef5ab3be92a5e7cdfdd35066ac3df56965a2 | sha256:5f7236d710393e5761522e4f6ea10cff9889ce7eed5b53c8b50e25bb1e608f7f |
| crates/mu-cli/tests/support/mod.rs | be4dfcb426111915c11ca6398155bdc0bb6e482a | sha256:225282cec2cc317d3684649f3d2132e94cd00bce35ab3bfe676060de388ec3c8 |
| crates/mu-cli/tests/support/presence.rs | a4dd4420c52cf1b04ff1b700fab2adc7c83e60ed | sha256:3d08cec6b4847fa92c49d8efd9e849532ef8da7ea2954196b80f4b814d62fc3f |
| crates/mu-cli/tests/telemetry.rs | a8dbe53f4cdef4f82b6c8a9de58d7c22e3f7436a | sha256:ea524f013e52e3c8a5ca0dae11088855703740b25d7b87a8d7d940e4f572564a |
| crates/mu-client/Cargo.toml | 91449a40257983ff9dd29c29cc0dd3ffe42e5d2c | sha256:e4eaa5f8f5c3deeef268788181f67709739c306d18b75685293fce2c9c5601a8 |
| crates/mu-client/src/client.rs | cfb03fef5279ef6c1a65a77eb1cc0826d55e60f1 | sha256:751ec06b05028d7e7d0d31a13ccdaa1a51be445ea2bba06e977373c707a90a46 |
| crates/mu-client/src/events.rs | a41d7e8bca328d6f618f1633e12057ac8f7fc39d | sha256:36fe085c1e418dfa5b57312135d86eb83e2c198b1b0e960101100cbc41a0585a |
| crates/mu-client/src/fake.rs | 5b0761ba0211edbb920bddff48c297ecb62ff21b | sha256:033985ccb3fa47ff2115840b735f144c5d39c9a1d69eec2a204dbf63be221e9e |
| crates/mu-client/src/lib.rs | 53d44f45e2e4ba7f3e03f9243a71e89a79b62550 | sha256:5f9a9ee0eb919a2f89c4efa311a462023d60e67dbd61354a650e4ca8a3752619 |
| crates/mu-client/src/presence.rs | ed3b79d9130c95028f1e19d7609aa7ce7fea0180 | sha256:2b78d9af202190a0f150f43f9dcac2a3bc4827fc4dca230c2005350e42c16752 |
| crates/mu-config/src/layer.rs | 4bf2128b7ed7fe0e29717caf582dd1fac0668559 | sha256:4218e8e20dc10483a01716f107d11fbb8d57200d21a44d7ff0373edd5b7bf3d5 |
| crates/mu-config/src/lib.rs | 8cb069f2810174d81b60e9400a1fe6a786e4ebf8 | sha256:7139295be3f195f042d62528890b7d6630307e62291885a3d50bd6ecd52b7232 |
| crates/mu-config/src/names.rs | 6a91873bfbf9d0ab65744815f0d9469a6c77664b | sha256:2e7a252a1534a7943cd4fa594683cc9a7afff834c9ba8dae46d31a14a5a717a4 |
| crates/mu-config/tests/names.rs | 8c19c80fe540d5fdb49c4d67c60bd69cc5812972 | sha256:e0df75a78b09d059fc3129d9ee7a296c54d5bad2719d3c292f18f987d3f6c303 |
| crates/mu-model/Cargo.toml | a7651e4996913f83dc459fbb75b3a12e85805a21 | sha256:5c357a6e1748675399bf152c40617a0d31ee6e532c85ccf37d78fc43ea1b2c75 |
| crates/mu-model/src/configure.rs | 32d542f0e5b324c4dec822f2f502567a4ccbde60 | sha256:08ae5904a06dcb4db5d3746e45f532ca5332fcd728b756b75af8b7f8cff11dbc |
| crates/mu-model/src/core.rs | 1206a7259622b36722eff57dab38495a74cbc8b3 | sha256:ddb9e2d83d177ba8d27b9dade4316d301b36647092a71945e6c001946bf2f80a |
| crates/mu-model/src/drive.rs | 728e42bcd9949e386d012fe92ebe48ef7e58d6af | sha256:ae573a243751897d6ccae60e8555ddac363fb591b2f0f8abe08b6b01850f614d |
| crates/mu-model/src/edge.rs | ee6f8e736a285f09e4c896ef7377824117686118 | sha256:d045669644c64050dd1a62d1307a2953f3741ed335cb1d33b0c9cd005f80af62 |
| crates/mu-model/src/input.rs | fb6202872e23396fd2fac9d44ee851b845f3a8c0 | sha256:939e174f5f27ca141af0cae3067a85f7128e965d9e1cdcaaa2ed0b9e02a44e33 |
| crates/mu-model/src/server.rs | d6ecf26554b688d62dcf967dc0b14fdc979bb96a | sha256:929eb220ba0028275459d99443d056944ea87e7b7525be55415c66cc36abbe19 |
| crates/mu-model/src/state.rs | 10be935522371db09a5333fc36a91525c6e7aef8 | sha256:357805035acd75dfd255e8a0939f5f1f81645cde60cef455887b30b91c2f885c |
| crates/mu-model/src/state/lines.rs | 80fda2078481f6c15c06ef1d5a82d00eb5ccbf43 | sha256:220eea860d9fcacf012101352b29794e48965f9b5867d7299ceeb2c9b206726a |
| crates/mu-model/src/state/session.rs | 00b8adad228af60b524169e5f2d5dd73378ecc3d | sha256:e1b4774c143b17615355cbc705e2874143bb80b5e2b708b8d19a24de1bee23b7 |
| crates/mu-model/src/state/sight.rs | ddf669918b78a3e9e2f8b3f69de4b51ea640a512 | sha256:ec05ae1db5a8d78ff5260cff0e5b7031a0957eff91c172da54f26ffe32e8f150 |
| crates/mu-model/src/texts.rs | 5d31c031bbdad9ce1ca586f72b428a7b0d6f081b | sha256:c862265184a44324da78f6f82b74053c646514215ea1eec42bb865fdfeb5173e |
| crates/mu-model/tests/drive.rs | e0b74ab0813da815169808d011c0d9f5af7143f7 | sha256:08adb25eb18de237cdcaa8ddf7603de36d1ccce4b669e199072b6f9b3e3b0a10 |
| crates/mu-model/tests/presence.rs | 2d6d069775ce4a858ca3f37e7070e514ca210541 | sha256:9d40393b88096ae013e153a5fa96c178df8435fb9ea8da1141fc48b1ce5d9a77 |
| crates/mu-model/tests/unseen.rs | 59e89fd165421c4af4fb82d8eb5965c1a0ee3938 | sha256:20b444b51988142787e126e02569e51f589da4990771a514e3fe2d0884614c18 |
| crates/mu-proto/proto/mu/v1/portal.proto | 182a38186641cb6e93c2ffa5726e01f90e4ec7e3 | sha256:cd32fe226bd89b79baa84eec80bb81992de26b609f78ead885b569b334977bba |
| crates/mu-server/src/access.rs | 6edc0e243f473e85796873e77476dbba4f2007fd | sha256:d078f297cb05dfe56897e2db56b2b5be77b5efb4216698aebbd2be90c5891dc9 |
| crates/mu-server/src/access/tests.rs | dbf4fc8a399c2e48a2ed3d54b6f309082f9a3351 | sha256:40abcdf71765f9931becbad7289c141bee0205603a380e19972aab47b951fa85 |
| crates/mu-server/src/devices.rs | 1e8e57e459dcdb24133532751b8bece5b4923e84 | sha256:8cd57d9a44effc33bf711ab1038feff484bfc11b5c67b8c3c0e4bbe0637af818 |
| crates/mu-server/src/devices/api.rs | a97d579f365bded0eb46ef5f11fee9794907cdcc | sha256:f68c61c44173fb7275c0821dc97eb8ec87b30332ba0bda163c8f4138d66067eb |
| crates/mu-server/src/devices/listener.rs | 2b8b615aaa2c43515daf860d8a7bd02b2a506fd1 | sha256:1afb8b3fafe50119857b11898bc1620a31e4c8d29bdeef4f834d8057b971e1e7 |
| crates/mu-server/src/devices/registry.rs | 790c9b05d67a6a03c223410d4e85de3ac48ee221 | sha256:2ca48ef14a325fc9ceae69844973e96ca09a5df860c32489a27e671ab59510ec |
| crates/mu-server/src/host.rs | 2a6768ce3a7b01592441d80f5248cf4026828f28 | sha256:1230fb92e593d27e1020963c421c9a3ff6c74c08f946a29622cc3d2f348a86ec |
| crates/mu-server/src/lib.rs | 489b385e3ed976120ad7adac4bc2d43e48c613b7 | sha256:f1b4d627de055d1e4b842bdff063cc9d2eb7dc6345b10f0b1499f5f76218849b |
| crates/mu-server/src/presence.rs | 16357dadd21a55fa9bd0a5ce269d2dd3ab6ade92 | sha256:41091747ceb731a7ca87f003ff2394c0e6611d44e311e250c5fd70bac4b1bae2 |
| crates/mu-server/src/presence/api.rs | 36b414f66c6ae2e44456e2f8b8a71f5073214c40 | sha256:094b1416bd0df17d67b339ef07cecc0ada75d594a7c8629e150d59aa4356c40d |
| crates/mu-server/src/presence/store.rs | d007193199357e99b7b418da1191fb538f310289 | sha256:5306ac15d7b8e0f3429d3b3e06fb8811a363638e3ddb50ef51627ff82974128d |
| crates/mu-server/src/presence/tests.rs | 4fbad2e2fbd04cefe1f87e5ad9c6a220821b027d | sha256:43915cee531a1b4c48d78ab18f8ed2524c206dea13cc7b779f3f8b5750d77b70 |
| crates/mu-server/src/serve.rs | b222d982c590c459df4f5a6eb830c3a053ae1552 | sha256:3868d5cfe1c37d813f584bf7ad9dcf0995197c08a92a9ba51f4ee06277d439ba |
| crates/mu-server/src/service.rs | 91577f9e5f8bdacc82d92a3742a0e606236f5103 | sha256:9e70517cb46aa52b4330c88745f4d6258ef11513d00e5aecb94c13736f36cb8a |
| crates/mu-server/src/store.rs | 3450c59958514c902a2c29483fbc44409ac92db7 | sha256:042eb6dee5dabc76de18152bf3f5e8d231e2c2c547dd737082bef3fbe211658d |
| crates/mu-server/src/store/rename.rs | a0df646333ede81135b0a53ce1a3ee86905b285f | sha256:0eee48ade05d7e9811c704194126734660a335cc7df2b635b3c7fcfa89396f0e |
| crates/mu-server/tests/data/presence-format-1.db | b7ec50bbb0153778beca29bad7c08112b0fb158e |  |
| crates/mu-server/tests/devices.rs | 713409b5c5b6853b66c78bc35f882102f6e76f50 | sha256:31694ec3289ef142d06117c9c30010837ef496861312c776a87b681df9587506 |
| crates/mu-server/tests/host.rs | 9b3d3a0c5a23bcd3ef5433d9db1a22000fd26e86 | sha256:99f4b766120efc86d5603b81129ad2e81be63e462269c639789698780c8f0814 |
| crates/mu-server/tests/presence.rs | be2e7a859b13b862a90c92ff8eafee69b7bddafc | sha256:1838eefd5bc7f8a4fb6840614281292ad8e17883dd08445327d0b7c535eb982f |
| crates/mu-server/tests/store.rs | c7c599eb25c1178d9f9256baf5a0ad1a95c6ec43 | sha256:35065d957f975b0e576f426e843dbc64a28f9be0b7f19faf0d5c9d3c4e12e074 |
| crates/mu-server/tests/support/mod.rs | f1710f8fcfa9baf31bc989f20a686cf5676396e1 | sha256:cb3c5bacfa936a81aecd5351918fdead9cdce30bd6ae7bf557bd1ce4384908ed |
| crates/mu-tui/src/model.rs | 8be936e0925197d4be728567949e3fc5d8c465f3 | sha256:da4723c87af0ddfe2baf7c9d729eab0faf55b1dfad8f29704e543588b9943b52 |
| crates/mu-tui/src/run.rs | 56aad37ba1dabe033682d5d85f4517992d478b14 | sha256:02be34848c7ef2deb1690b98da4fb9126720c996666e22d791f86164e25f67c9 |
| crates/mu-tui/src/screen.rs | cd8ee3d735d6835e10e833633d79a747c8e32eac | sha256:ea5fb83f272600a42f250d1b96a6dabe9e76d7625ab1e7772ad591c52afd1307 |
| crates/mu-tui/src/update.rs | a7922267eda4d0bfdc1d9b0af46e0121cfeba196 | sha256:49eaa78494ed405d9c77cdfebb12c38568dff4cd3ff3d5213b8f9b0bb22abf80 |
| crates/mu-tui/src/view.rs | f00fa358e190179bf5ba36fdd109611c774630d0 | sha256:8fe07ee0e5971488401283c40252b1a1eaab95558cc3db3e30385586fe59c023 |
| crates/mu-tui/tests/app.rs | 7a2442117741f11c12e60d2e76ffb9be6585fb8d | sha256:fbc44efc59e59ca59f400a8dc88f847231c6f2c600cd34ae121062fd4f9114aa |
| crates/mu-tui/tests/probe.rs | 794cdce2a8cf2759aeb1b69c991eadf131a22480 | sha256:c4d805c0f51281d6e8764ece7db62b4283abc711bcfbb88b51d1e880320febee |
| crates/mu-tui/tests/screen.rs | dcfdb136c9b71cd43e7133529ebd2f2b4922909d | sha256:ca8e33c7fc6028b37aeacd846ad35071fc12a7744feb27365eb7334feeddb769 |
| crates/mu-tui/tests/support/client.rs | 6f35f339ba2615c0b47707f13a2de5a4e9140eae | sha256:1d71e717b3b00286ec6ca87cf4f9725e8449f8079b4b875e55136edcab3209d8 |
| crates/mu-tui/tests/update.rs | d88c4218c5425d2f60424a9ecab72bc6156d898f | sha256:af06887ebf308bd4ed1d023ab0a006071d3154a3d6fa1d0ff94079973b6dc28c |
| docs/src/assets/diagrams/target-state.dark.svg | 99d6ee22482c985a3d5a66900b8966035f9d45e9 | sha256:303d3db17b5bbec3ece0057dbd6e7324a374ac70df12cf3ea413bb8b81916d62 |
| docs/src/assets/diagrams/target-state.json | 2d201b047d3679f7a2bb5b5371460f201c90946c | sha256:5276de8baec51610b705dcec9808d321ee59d45b16ca6a7ef919310c21c5dd06 |
| docs/src/assets/diagrams/target-state.light.svg | d814fe228b8eb186cb268503f9edfaac37af6e08 | sha256:303d3db17b5bbec3ece0057dbd6e7324a374ac70df12cf3ea413bb8b81916d62 |
| docs/src/content/docs/architecture/server-and-clients.mdx | 81b1b6bbe7f22e09db2f0f554f2d6d876556f704 | sha256:6ffc407957d96119a6d3d7ad3c425b418c6ae3defe75693c692c74ff04b382a2 |
| docs/src/content/docs/architecture/target.mdx | 14a25d8af5ef35f4c785fe1079cf80a3c9774e99 | sha256:06575e5fad7c10822ac7c4af7bd1200065faea1006d0ae4a1a5c1e0f9c609677 |
| docs/src/content/docs/contributing/stored-data.md | eae35feb8f8232466879c172e710f67633c86a86 | sha256:bc5983782fdc6673b1a342d66454ec69f7fff02fe878a6fb98e6c1f5f0b6a382 |
| docs/src/content/docs/decisions/api-access.md | db1db9d975768707d201aba90ff33973a6660297 | sha256:219a93413e6a1e03a93a25f39bfc494bcd6068c3ea865dbb1d3df7cd4183490a |
| docs/src/content/docs/decisions/client-layers.md | 9a26afc3004b64105a63507ddb1d2e9be064d35c | sha256:ebc70ed42793717011f19871a6d8979513a63bcd6ff4b87d457ee11dc82cc8ff |
| docs/src/content/docs/decisions/command-names.md | ec995302c95fc9b2b6a15f3adcc9a2f1fecfadd2 | sha256:fb4fe91469457662f2fd4477a5b97ea592c19b17b5dd450df377b03895240563 |
| docs/src/content/docs/decisions/presence.md | 1b3a224b1753ab5dc718ba7779cca0bfb57d2208 | sha256:0ee01671e622590af02a367675c1b599b9a2b5cd923a93e8d4315120dcd23dfc |
| docs/src/content/docs/decisions/telemetry.md | b97c7f0ae283c7b0581b6eb4c1313639f0a24870 | sha256:be2f38fed592f1b5e9bf5ab9c48015cd1c47f6335c172dc87fdd4a51af952354 |
| docs/src/content/docs/glossary.md | 0dec3596938019589fcaa1a3f84dd49240fb7b9b | sha256:b7b72f00e2d5b7eb4d673f314d8f134fd2240e00dd6dbeb35a2d901f76a43ed9 |
| docs/src/content/docs/guides/client.md | 697dc8e028a4fa55158ae743b75af43832e1cfdd | sha256:817d86a016726da7472c775d9dd6c5b1508c2722876db320971f5fac78663cd9 |
| docs/src/content/docs/guides/devices.md | 5331ab85f2b6d8991b4be30b0e94e20feb1a57a0 | sha256:4181d0a364a972bc236fb50e94fe5eab1903c6f38fd02bd552bcd7876e8d6a4a |
| docs/src/content/docs/guides/first-run.md | cb879b7f63a9d9736aff2b5ce2af4029c4d7b236 | sha256:78358db735ec268854960d01a8a071550e32956c31e7f7817201396939d66d01 |
| docs/src/content/docs/guides/layouts.md | ff4f6031c5a9cb6b2e271b9d0d0662a5d687345c | sha256:4759bb8b4fd564537e0fac7862cb6e1e609009abd29d842a8a0c99e4c8502504 |
| openspec/changes/presence/.openspec.yaml | 6f382064d13e4b12aea97e07661231b76c8c8a56 |  |
| openspec/changes/presence/clarify.md | d405b8558ce1d6d294f8c8a756f7f1c4f6d0080b |  |
| openspec/changes/presence/design.md | f0d8e8c59bbec43629b375be53a90646dd3354fc |  |
| openspec/changes/presence/explore.md | b14b2417980800a930a63a4e506d08ebf68ccf44 |  |
| openspec/changes/presence/proposal.md | 380d5cae98b975c8dc42e46922a6a6356d4a7f60 |  |
| openspec/changes/presence/specs/api-access/spec.md | 744a693ac2ee3e61197d7920afefc99a0cab6238 |  |
| openspec/changes/presence/specs/client-config/spec.md | 483be3fe6fd2190ed035870b99e2aa5c9c6e681d |  |
| openspec/changes/presence/specs/client-model/spec.md | 3e54e2a4c586a42fa105e8e61d08ebe854085015 |  |
| openspec/changes/presence/specs/config-store/spec.md | efe0ffef36212c416d37efe9b183c57010a44375 |  |
| openspec/changes/presence/specs/device-pairing/spec.md | 79f8f55fdb28279a6668785263a53d637fc6baf0 |  |
| openspec/changes/presence/specs/device-presence/spec.md | 9a988d8c8a42fcb1bade882f1b383bcca2603cc6 |  |
| openspec/changes/presence/specs/telemetry/spec.md | 94a517f572c60a686abf60cec061cb0a336c7f1f |  |
| openspec/changes/presence/specs/terminal-client/spec.md | 96f8063d68df068b56271d9a422af5dc22f8a532 |  |
| openspec/changes/presence/tasks.md | sha256:e715369857365e2a3fb1a75c4f5f71890fd28499caabda56d5c518a6e8e8d4d5 |  |
| openspec/review.json | absent |  |

## Plan review (2026-12-23)

Verdict approve at head f06e28f518f738a252cf6fac7d89455e86c487ef.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
