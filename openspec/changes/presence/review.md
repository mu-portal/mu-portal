---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-23T23:12:59+00:00
head: 89908e88640f0b64fd367acbde4bd23e58d61a97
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
| R-16 | verify | blocker | in-change | ver-1.1: Task 8.2 is not done. It is the suite review of the branch, so the exception for this review and the archive does not cover it. openspec/config.yaml puts that review after this one passes, so the task cannot be done before this review.; ver-8.2: Task 8.2 is not done: '8.2 Run /sb-agent-skills:suite-review on the branch, and fix or triage each blocker and major finding.' Its command mise run check passed in the verification runs, so only the suite review is left. The operation guidance of the project puts that review after this one. | tasks.md > 8. Reviews and checks — "- [ ] 8.2 Run /sb-agent-skills:suite-review on the branch, and fix or triage each blocker and major finding." | ver-1.1: Run the suite review, fix or triage its blocker and major findings, and tick 8.2. To keep the order of openspec/config.yaml, move this step out of the checkbox tasks, for example into the list `Workflow follow-up` of tasks.md.; ver-8.2: Run the suite review, triage its findings and tick 8.2. If the operator keeps the order of the operation guidance, close this row with that reason. |  |  | unmet-requirement |
| R-17 | verify | blocker | in-change | An output pane that the open search view covers still counts as visible. `draw_output` adds it to `at_newest`, and `draw_modal` then clears the same cells and draws the search view over them. Nothing removes the pane from the list, so `tell_shown` gives it to the core. A line that comes while the person reads the search view counts as seen, and its mark goes on each other client. D10 says that such a pane is not drawn. | crates/mu-tui/src/view.rs:1063 — "if state.anchor().is_none() && !area.is_empty() {" | In `view`, after the modal has its place, remove from `at_newest` each pane whose area the box of an open search view covers. Add a case to `crates/mu-tui/tests/update.rs` that opens the search view, gives a line of `main`, asserts that the position stays, closes the view and asserts that the position goes up. |  | severity? should-fix 0.80 | wrong-behaviour |
| R-18 | verify | blocker | in-change | `a_scrolled_pane_leaves_the_mark` waits until the terminal shows the older page, but the next step needs the core of `desk` to have the new list of panes. The client writes the frame first and calls `tell_shown` after it, and the driver feeds the core on another thread. Failing order: the frame reaches the terminal, the thread of the loop is preempted, the test sends `hello`, the driver gives that line to the core with the old list, the line of `main` counts as seen, and then `tell_shown` runs. The position is then not below `seq`, with correct code. | crates/mu-cli/tests/presence.rs:177 — "desk.wait_rows("an older page", \|rows\| {" | After the wait for the older page, call `type_in(&mut desk, " more")` before `game_says`. The loop reads that key only after `tell_shown` of the frame before, so its text on the screen proves that the core has the new list. |  |  | false-test |
| R-19 | verify | blocker | in-change | The helper `two_screens` waits until the top row of `laptop` shows `[beta/bryn]`, but its callers need the core of `laptop` to no longer have the pane of `alpha/aria` in its list. That list changes in `tell_shown`, after the frame is on the terminal. Failing order: the frame of `laptop` reaches the terminal, its loop thread is preempted, the test types into `desk` and sends a line to `alpha/aria`, and the driver of `laptop` gives the line to the core with the old list. `laptop` then reports the line as seen, so `alpha/aria*` never shows, with correct code. | crates/mu-cli/tests/presence.rs:58 — "wait_tabs(&laptop, "alpha/aria [beta/bryn]").await;" | In `two_screens`, also call `type_in(&mut laptop, "draft")` after the wait for the tabs, as the helper does for `desk`. |  |  | false-test |
| R-20 | verify | blocker | in-change | ver-2.1: Task 8.2 is not done: the suite review of the branch has no result yet. The operation guidance of apply.json puts it after this review passes, so its place in the order is the only reason that it is open.; ver-4.1: Task 8.2 is not done: the suite review of the branch has no recorded end. It is no proof task, and its step is neither this review nor the archive. | tasks.md > 8. Reviews and checks — "8.2 Run /sb-agent-skills:suite-review on the branch, and fix or triage each blocker and major finding." | ver-2.1: Run the suite review, fix or triage its blocker and major findings, and tick 8.2. If the order of the workflow puts it after this review, the owner of the round can dispose of this row on that ground.; ver-4.1: Run the suite review, fix or triage its blocker and major findings, and tick the box of 8.2 after `mise run check` exits 0. |  |  | unmet-requirement |
| R-21 | verify | blocker | deviates-design | After a position of the person covers only a part of an entry, the core takes the next number as its first unseen event, although no unseen line has that number. The reported position is then lower than the requirement states, so a line that this client showed stays uncovered. | crates/mu-model/src/state/sight.rs:70 — "*first = (*first).max(read + 1);"; scope basis: design.md > D7: What the core counts as seen — "A position that is lower than the last event of an entry moves the first unseen event to the next number." | Keep the numbers of the unseen events of an entry, so that a partial cover moves to the next real one, and correct D7. Add a test with the lines 10 and 20 in a hidden output, line 15 in main and then the position 10 of the person, which expects 19. If the owner accepts the lower position, state it in the requirement and in Not covered of design.md instead. |  | scope? in-change 0.82; severity? should-fix 0.72 | unmet-requirement |
| R-22 | verify | blocker | in-change | The new column of the current world moved the key hash of mu device list from index 4 to index 5. The test one_key_for_two_servers still compares index 4, which is now the current world. Laptop never attached on either server, so it compares `-` with `-` and passes also when the two servers show different hashes. No other test compares the hash of two lists. | crates/mu-cli/tests/pairing.rs:671 — "row(&desk, "laptop").await[4]," | Compare index 5 of both rows in one_key_for_two_servers, and assert that it has 16 characters, so a later column cannot hide the hash again. |  |  | false-test |
| R-23 | verify | blocker | in-change | a_revoke_whose_caller_leaves still passes when revoke_device awaits the two steps inline with no tokio::spawn. The test does not hold the connection open. All tasks share one thread, and the connection task ends in the same run of the scheduler that removed the device. So remove_device runs before the test sees the device gone and aborts the caller. The abort then needs a RST_STREAM over the socket, which comes later still. The inline handler gives the same result, so the GIVEN 'its connection needs a moment to end' never holds. | crates/mu-server/tests/devices.rs:1101 — "while file.device_named("laptop").unwrap().is_some() {" | Hold the end of the connection in the test. For example, put the two steps of revoke_device into one function, and test it in the crate with a Registered that the test keeps. Start the revoke, drop its caller while the token is held, assert that the record still exists, drop the Registered, and wait until the record is gone. Check that the test fails without the spawn. |  |  | false-test |
| R-24 | verify | blocker | in-change | `the_span_of_a_report_ends_early` waits only until `ListDevices` shows the record as attached. The next step needs the ended span of the report, which `traced` holds and not the presence state. The server runs on a runtime with several threads. Order that fails with correct code: worker A attaches the client and releases the lock of the presence, and the OS pauses it before `traced` drops the span. Worker B answers `ListDevices`, the test calls `Send`, and the span of `Send` starts. Worker A then goes on and ends the span of the report, so its end is after the start of `Send` and the assertion fails. | crates/mu-cli/tests/telemetry.rs:1536 — "let _desk = attach(client.clone(), client, "desk").await;" | Start the server with `OTEL_BSP_SCHEDULE_DELAY` set to 100, as `a_bad_first_report_marks_its_span` does. After `attach`, wait until the collector has the span `mu.v1.PlayService/ReportPresence`, and only then call `send_text`. The exported span proves that it ended while the call is still open. |  |  | false-test |
| R-27 | verify | blocker | in-change | the requirement 'A read position stops before an unseen line' is PARTIAL: Each of the four scenarios holds and has a test. The sentence breaks on one input: "The core SHALL report, for each stream of a seen line, the number of the last event before the first unseen line of that stream." With the layout of the first scenario, the lines 10 and 20 come in combat and main and stay hidden, and line 15 in main is visible. Then the position 10 of the person for main comes. The first unseen line of main is now 20, so the position is 19. The core reports 10, because Entry::cover sets the first unseen event to 11, a number that no unseen line has. Line 15 stays uncovered, so another client whose layout does not show line 20 keeps the mark for a line that the person saw. D7 of design.md states this shortcut, but neither the requirement nor Not covered does. The spec or the code must change. | review > requirement — "A read position stops before an unseen line" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-28 | verify | blocker | in-change | the requirement 'WatchPresence gives the records and the positions' is PARTIAL: The code does what the requirement states. The scenario `A caller with the scope read` says that the device gets the positions of the person, and no test reads a position on the stream of a device with the scope `read`. `a_device_with_the_scope_read_reports_nothing` reads only the record `desk` there, and reads the positions on the Unix socket. See ver-1. The other three scenarios have a full test. | review > requirement — "WatchPresence gives the records and the positions" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-29 | verify | blocker | in-change | the requirement 'A revoke removes the record of the device' is PARTIAL: The code holds for the whole sentence and each scenario. The scenario 'A caller that leaves during the revoke' has no test that fails without its behavior: a_revoke_whose_caller_leaves aborts the caller only after the server removed the record, so it also passes with no task of its own for the revoke (ver-1). | review > requirement — "A revoke removes the record of the device" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-30 | verify | blocker | in-change | the requirement 'The client reads the focus of its window' is PARTIAL: The code holds. The scenario `The mode of the terminal` has no test that fails without its behavior: `the_focus_report_goes_on_and_off` calls `report_focus` itself, and the tests of the built client send the focus bytes without a check that the client asked for them. If the call at `crates/mu-tui/src/run.rs:130` goes, each test still passes and no terminal reports its focus. Add a test like `bracketed_paste_at_the_start_and_at_exit` of `crates/mu-cli/tests/client.rs` that reads `ESC [ ? 1004 h` after the start and `ESC [ ? 1004 l` after the quit. | review > requirement — "The client reads the focus of its window" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-31 | verify | blocker | in-change | the requirement 'Only a drawn pane at its newest row counts' is PARTIAL: Both scenarios hold and have tests. The code breaks the sentence "The client SHALL count a pane as visible for the read positions only if the last frame drew the pane". Input: the search view is open over the pane of `alpha/aria`, and the game sends a line. The pane is not on the screen, and D10 says that it is not drawn, but the client counts it as visible and reports the line as seen. See ver-1. | review > requirement — "Only a drawn pane at its newest row counts" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-25 | verify | should-fix | in-change | The test of the scenario `A caller with the scope read` never checks that the device with the scope `read` gets the positions of the person. It reads the device's own stream only for the record `desk`, and it checks the positions on a second reader on the Unix socket. A server that leaves the positions out for a `read` caller passes each test. | crates/mu-server/tests/devices.rs:1029 — "reader.until(\|message\| holds(message, "desk", true)).await;" | In `a_device_with_the_scope_read_reports_nothing`, wait on the reader of the device for a message that holds the record `desk` and the position 10 of the stream `main` of `alpha/aria`. |  |  | false-test |
| R-26 | verify | should-fix | in-change | A rename can lower a position of the person that a client just reported for the new id, against I1. The store puts the renamed world into the engine, which connects it with `autoconnect`, and then deletes the old password item, which can be a call of the 1Password program. The presence moves only after that. In between, a client can see a new line and report it for the new id. `Presence::rename` then drops that row as an old one and puts the lower position of the old id there. The client does not report the number again in the same call, so a client that starts later shows `*` for lines that the person saw. | crates/mu-server/src/service.rs:1749 — "presence.rename(&names.0, &names.1);" | Move the presence as soon as the journal took the new id, before the renamed world enters the engine. For example, let `Store::rename_world` call a function of its caller between the steps and `finish`. |  |  | wrong-behaviour |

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

## Judge

judge: 22 questions, 0.001 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| The calls that need the scope read | MET | crates/mu-server/src/access/policy.cedar:10 — "action == Action::"mu.v1.ViewService","; crates/mu-proto/proto/mu/v1/portal.proto:45 — "rpc WatchPresence(WatchPresenceRequest) returns (stream WatchPresenceResponse);"; crates/mu-server/src/access/tests.rs:36 — "("/mu.v1.ViewService/WatchPresence", Scope::Read),"; crates/mu-server/src/access/tests.rs:153 — "assert_eq!(code, expected, "{path} at {scope:?}");" |  | 3 |
| The calls that need the scope play | MET | crates/mu-server/src/access/policy.cedar:17 — "action in [Action::"mu.v1.PlayService", Action::"mu.v1.LayoutService"],"; crates/mu-proto/proto/mu/v1/portal.proto:74 — "rpc ReportPresence(stream ReportPresenceRequest) returns (ReportPresenceResponse);"; crates/mu-server/src/access/tests.rs:43 — "("/mu.v1.PlayService/ReportPresence", Scope::Play),"; crates/mu-server/src/access/tests.rs:151 — "Err(ErrorCode::PermissionDenied)"; crates/mu-server/tests/devices.rs:1032 — "assert_eq!(code, ErrorCode::PermissionDenied);" |  | 3 |
| The calls that only the host can make | MET | crates/mu-server/src/access/policy.cedar:39 — "principal.listener == "unix""; crates/mu-server/src/access.rs:217 — ""this works only on the host of the server".to_owned()"; crates/mu-server/src/access/tests.rs:65 — "("/mu.v1.DeviceService/ForgetDevices", Scope::Owner),"; crates/mu-server/src/access/tests.rs:183 — "Some("this works only on the host of the server")"; crates/mu-server/src/access/tests.rs:197 — "assert_eq!(answer.into_owned().devices, []);" |  | 3 |
| The table seen sets when a line counts as seen | MET | crates/mu-config/src/layer.rs:104 — ".filter(\|minutes\| *minutes <= Self::MAX)"; crates/mu-config/src/layer.rs:304 — "#[serde(deny_unknown_fields, rename_all = "kebab-case")]"; crates/mu-server/src/store.rs:900 — "seen: merged.seen.unwrap_or_default().rules(),"; crates/mu-cli/src/config_verb.rs:172 — ""seen.idle-minutes" => Some(toml::Value::Integer(reply.seen.idle_minutes.into())),"; crates/mu-model/src/configure.rs:47 — "self.sight.set_rules(rules);"; crates/mu-model/src/state/sight.rs:233 — "(self.window_focus \|\| !self.rules.terminal_focus)"; crates/mu-cli/tests/config_store.rs:1089 — "assert!(has_line(&output, "seen.idle-minutes = 10 # default"));"; crates/mu-cli/tests/config_store.rs:1102 — "let of_all = "seen.terminal-focus = false # clients/global.toml";"; crates/mu-cli/tests/config_store.rs:1114 — "for (device, line) in [("laptop", highest), ("tablet", lowest)] {"; crates/mu-cli/tests/config_store.rs:1134 — "bad_seen("idle-minutes = 1441", "idle-minutes").await;"; crates/mu-model/tests/presence.rs:119 — "assert_eq!(position(&rig, ARIA, "main"), Some(10));" |  | 3 |
| The fields of a client layer | MET | crates/mu-config/src/layer.rs:113 — "#[serde(deny_unknown_fields)]"; crates/mu-config/src/layer.rs:129 — "pub seen: Option<Seen>,"; crates/mu-server/src/store.rs:526 — "let mut layer: ClientLayer = match parse_toml(&path, text, Hidden::All) {"; crates/mu-core/src/world/parse.rs:56 — "ConfigError::field(place, path, "is not a valid field or value")"; crates/mu-cli/tests/config_store.rs:1072 — "one_line_with(&show_dir(&dir).await, &["clients/global.toml", "server"]);"; crates/mu-cli/tests/config_store.rs:1078 — "one_line_with(&show_dir(&dir).await, &["clients/global.toml", "colour"]);"; crates/mu-cli/tests/config_store.rs:1145 — "one_line_with(&show_dir(&dir).await, &["clients/global.toml:1:"]);"; crates/mu-cli/tests/config_store.rs:1518 — "one_line_with(&show_dir(&dir).await, &["clients/global.toml", "layout"]);"; crates/mu-cli/tests/config_store.rs:1619 — ""world-layouts.\\"alpha/aria\\" = \\"bare\\" # clients/global.toml"" |  | 3 |
| When a line counts as seen | MET | crates/mu-model/src/state/sight.rs:233 — "(self.window_focus \|\| !self.rules.terminal_focus)"; crates/mu-tui/src/update.rs:286 — "TermEvent::Key(_) \| TermEvent::Mouse(_) \| TermEvent::Paste(_) => core.used(),"; crates/mu-tui/src/model.rs:710 — "self.core.shows(self.told.clone());"; crates/mu-model/tests/presence.rs:95 — "assert_eq!(position(&rig, ARIA, "main"), Some(seen), "{minutes}");"; crates/mu-model/tests/presence.rs:107 — "assert_eq!(position(&rig, ARIA, "main"), Some(10));"; crates/mu-tui/tests/update.rs:6016 — "assert_eq!(client.position("main"), Some(30));" |  | 3 |
| The lines that a pane shows | MET | crates/mu-model/src/state/sight.rs:379 — "is_routed && in_tab && !(kind == Kind::Prompt && matches!(pane.owner, Owner::Worlds(_)))"; crates/mu-model/tests/presence.rs:136 — "[Some(11), None]"; crates/mu-model/tests/presence.rs:151 — "assert_eq!(position(&rig, ARIA, "pages"), None);"; crates/mu-model/tests/presence.rs:167 — "assert_eq!(position(&rig, BRYN, "main"), None);"; crates/mu-model/tests/unseen.rs:445 — "assert!(!marks(&rig, \|rig\| rig.line_in(BRYN, "news", &["chat"])));" |  | 3 |
| A read position stops before an unseen line | PARTIAL | crates/mu-model/src/state/sight.rs:70 — "*first = (*first).max(read + 1);"; crates/mu-model/src/state/sight.rs:144 — "\|first\| first - 1,"; crates/mu-model/tests/presence.rs:194 — "[Some(9), None]"; crates/mu-model/tests/presence.rs:208 — "assert_eq!(position(&rig, ARIA, "main"), Some(11));"; crates/mu-model/tests/presence.rs:216 — "assert_eq!(position(&rig, ARIA, "main"), Some(10));"; crates/mu-model/tests/presence.rs:226 — "assert_eq!(position(&rig, ARIA, "chat"), None);" | Each of the four scenarios holds and has a test. The sentence breaks on one input: "The core SHALL report, for each stream of a seen line, the number of the last event before the first unseen line of that stream." With the layout of the first scenario, the lines 10 and 20 come in combat and main and stay hidden, and line 15 in main is visible. Then the position 10 of the person for main comes. The first unseen line of main is now 20, so the position is 19. The core reports 10, because Entry::cover sets the first unseen event to 11, a number that no unseen line has. Line 15 stays uncovered, so another client whose layout does not show line 20 keeps the mark for a line that the person saw. D7 of design.md states this shortcut, but neither the requirement nor Not covered does. The spec or the code must change. | 3 |
| The position of the person clears the mark | MET | crates/mu-model/src/state/sight.rs:337 — "entry.cover(self.person.read(id, &entry.streams));"; crates/mu-model/src/state/sight.rs:239 — "let read = if self.person.journal == self.journal {"; crates/mu-model/tests/unseen.rs:469 — "assert!(!unseen(&rig, BRYN));"; crates/mu-model/tests/unseen.rs:478 — "assert!(unseen(&rig, BRYN));"; crates/mu-model/tests/unseen.rs:499 — "assert!(!unseen(&rig, BRYN));"; crates/mu-model/tests/unseen.rs:509 — "assert!(!unseen(&rig, BRYN));"; crates/mu-model/tests/unseen.rs:522 — "assert!(unseen(&rig, BRYN));" |  | 3 |
| A visit clears the mark on one client | MET | crates/mu-model/src/state/sight.rs:283 — "world.visited = world.visited.max(last.unwrap_or(0));"; crates/mu-model/src/state.rs:553 — "self.visit_focused();"; crates/mu-model/tests/unseen.rs:537 — "assert_eq!((unseen(&rig, BRYN), reported(&rig)), (false, vec![]));"; crates/mu-model/tests/unseen.rs:549 — "assert_eq!((unseen(&rig, BRYN), reported(&rig)), (false, vec![]));" |  | 3 |
| A lost connection that no output shows | MET | crates/mu-model/src/state/sight.rs:366 — "if kind == Kind::Lost && routed.is_empty() {"; crates/mu-model/tests/presence.rs:274 — "assert_eq!(position(&rig, BRYN, "main"), Some(20));" |  | 3 |
| The core reports its presence | MET | crates/mu-client/src/presence.rs:141 — "(false, true) => Some(sent + USE_WAIT),"; crates/mu-client/src/presence.rs:142 — "(false, false) => Some(sent + REPORT_WAIT),"; crates/mu-model/src/state.rs:427 — "self.sight.state(self.focused())"; crates/mu-client/src/presence.rs:257 — "assert_eq!((seqs(&report), seconds), (vec![100], 1));"; crates/mu-client/src/presence.rs:270 — "(vec![], 3_500, 10)"; crates/mu-client/src/presence.rs:279 — "assert!(wait.is_err());"; crates/mu-client/src/presence.rs:293 — "assert_eq!(world.as_deref(), Some("beta/bryn"));"; crates/mu-client/src/presence.rs:311 — "assert_eq!(*calls.lock().unwrap(), [[7], [7], [7]]);" |  | 3 |
| The core goes on with no presence | MET | crates/mu-client/src/presence.rs:110 — "refusal: Refusal::PermissionDenied,"; crates/mu-model/src/drive.rs:143 — "pending().await"; crates/mu-model/tests/drive.rs:279 — "assert!(server.reports.is_empty());"; crates/mu-model/tests/drive.rs:280 — "assert_eq!(server.core.snapshot().alert, None);"; crates/mu-model/tests/drive.rs:310 — "("laptop", vec![(ARIA, 1)])"; crates/mu-cli/tests/remote.rs:281 — "wait_tabs(&paired, "alpha/aria [beta/bryn]").await;"; crates/mu-cli/tests/remote.rs:290 — "wait_tabs(&on_host, "[alpha/aria] beta/bryn*").await;" |  | 3 |
| Another journal clears the positions | MET | crates/mu-model/src/state/sight.rs:308 — "let kept = if same { last } else { 0 };"; crates/mu-model/src/state/sight.rs:332 — "if self.person.journal != self.journal {"; crates/mu-client/src/presence.rs:52 — "let last = last.filter(\|last\| last.journal_id == state.journal_id);"; crates/mu-model/tests/unseen.rs:566 — "("another", vec![("main".to_owned(), 5)])"; crates/mu-model/tests/unseen.rs:574 — "assert!(unseen(&rig, BRYN));" |  | 3 |
| A shown line gives the unseen mark | MET | crates/mu-model/src/server.rs:317 — "let news = lost \|\| self.is_news(index, event, streams, keys);"; crates/mu-model/src/server.rs:344 — ".filter(\|name\| !name.is_internal() && !layout.is_quiet(name))"; crates/mu-model/src/state/sight.rs:76 — "self.last_news > visited"; crates/mu-model/src/state.rs:432 — "self.focused() != Some(world) && self.sight.has_news(world)"; crates/mu-model/tests/unseen.rs:116 — "assert!(marks(&rig, \|rig\| rig.line(BRYN, "news")));"; crates/mu-model/tests/unseen.rs:320 — "assert!(!marks(&rig, \|rig\| rig.next_event(prompt_in("> ", &["chat"]))));"; crates/mu-model/tests/unseen.rs:445 — "assert!(!marks(&rig, \|rig\| rig.line_in(BRYN, "news", &["chat"])));" |  | 3 |
| A lost connection gives the unseen mark | MET | crates/mu-model/src/server.rs:217 — "&& self.session.at(index).state() == WorldStatus::Connected;"; crates/mu-model/src/server.rs:312 — "(true, _) => Kind::Lost,"; crates/mu-model/src/state/sight.rs:337 — "entry.cover(self.person.read(id, &entry.streams));"; crates/mu-model/tests/unseen.rs:339 — "assert!(marks(&rig, \|rig\| rig.next_event(disconnected())));"; crates/mu-model/tests/unseen.rs:185 — "assert!(!marks(&rig, \|rig\| rig.next_event(disconnected())));"; crates/mu-model/tests/unseen.rs:459 — "read(&rig, JOURNAL, 20);"; crates/mu-model/tests/unseen.rs:460 — "assert!(!unseen(&rig, BRYN));" |  | 3 |
| An attached client gets a new configuration | MET | crates/mu-server/src/store.rs:1686 — "let changed = current.store_hash != part.store_hash;"; crates/mu-server/src/service.rs:641 — "store_hash: parts.borrow_and_update().store_hash().to_owned(),"; crates/mu-client/src/events.rs:191 — "messages.flat_map(\|message\| futures::stream::iter(watch_events(message)))"; crates/mu-model/src/server.rs:124 — "let stale = self.follow.hash(hash);"; crates/mu-model/src/configure.rs:50 — "for text in notices.iter().filter(\|text\| !last.contains(text)) {"; crates/mu-cli/tests/client.rs:1716 — ".wait_top("the focus", \|top\| top.contains("[beta/bryn]"))"; crates/mu-cli/tests/client.rs:1758 — "alt_n_moves_the_focus(&mut client).await;"; crates/mu-cli/tests/client.rs:1784 — "alt_n_moves_the_focus(&mut client).await;"; crates/mu-cli/tests/client.rs:1795 — "assert_eq!(client.dims_right_of_the_divider("> hello"), [true; 7]);"; crates/mu-cli/tests/client.rs:1815 — ".any(\|row\| support::is_warning(row) && row.contains("clients"))"; crates/mu-server/tests/config_api.rs:110 — "second.store_hash != first.store_hash && second.store_hash == store.client().store_hash(),"; crates/mu-tui/tests/update.rs:676 — "assert_eq!(notices_of(&model, "laptop.toml: bad"), 1);" |  | 3 |
| A line of mu device list shows the presence | MET | crates/mu-cli/src/device_verb.rs:239 — "_ if device.attached => "attached".to_owned(),"; crates/mu-cli/src/device_verb.rs:240 — "None => "not attached".to_owned(),"; crates/mu-cli/src/device_verb.rs:277 — "_ if device.on_host => "host","; crates/mu-cli/tests/pairing.rs:473 — "assert_eq!(row[1..3], ["host", "-"]);"; crates/mu-cli/tests/pairing.rs:476 — "assert_eq!(row[4..], ["alpha/aria", "-"]);"; crates/mu-cli/tests/pairing.rs:484 — "assert_eq!(row(&server, "laptop").await[3..5], ["not attached", "-"]);" |  | 3 |
| mu device list shows the paired devices | MET | crates/mu-server/src/devices/api.rs:225 — "devices.sort_by(\|a, b\| a.name.cmp(&b.name));"; crates/mu-server/src/devices/api.rs:100 — "let paired = self.devices().list().map_err(\|error\| file_status(&error))?;"; crates/mu-cli/src/device_verb.rs:256 — "return "no devices\\n".to_owned();"; crates/mu-cli/src/device_verb.rs:291 — "let hash: String = device.key_hash.chars().take(HASH_SHOWN).collect();"; crates/mu-cli/tests/pairing.rs:463 — "assert_eq!(row[3..5], ["attached", "alpha/aria"]);"; crates/mu-cli/tests/pairing.rs:496 — "assert_eq!(starts, [["laptop", "play"], ["laptop", "host"]]);"; crates/mu-cli/tests/pairing.rs:502 — "assert_eq!(devices(&server).await, NO_DEVICES);"; crates/mu-cli/tests/pairing.rs:643 — "fails_naming(&output, &["j.db.devices", "0644"]);" |  | 3 |
| A device is attached while a client reports | MET | crates/mu-server/src/presence.rs:158 — "self.presence.detach(self.client);"; crates/mu-server/src/presence/api.rs:55 — "while let Some(report) = next(api, &mut requests).await? {"; crates/mu-server/tests/presence.rs:288 — "reader.until(\|message\| holds(message, "desk", false)).await;"; crates/mu-server/src/presence/tests.rs:140 — "assert!(rig.record(&desk).unwrap().is_attached);"; crates/mu-server/tests/presence.rs:311 — "assert_eq!(server.state().await.records, []);" |  | 3 |
| The record holds the last use and the current world | MET | crates/mu-server/src/presence.rs:541 — ".max_by_key(\|(id, client)\| (client.last_used_ms, **id));"; crates/mu-server/src/presence/tests.rs:150 — "assert_eq!(rig.current_world(&desk).as_deref(), Some(ARIA));"; crates/mu-server/src/presence/tests.rs:160 — "assert_eq!(rig.current_world(&desk).as_deref(), Some(BRYN));"; crates/mu-server/src/presence/tests.rs:173 — "assert_eq!(rig.record(&desk), Some(left));" |  | 3 |
| The clock of the server gives the time of the last use | MET | crates/mu-server/src/presence.rs:490 — ".saturating_sub_unsigned(report.used_ago_ms)"; crates/mu-server/src/presence/tests.rs:181 — "assert_eq!(rig.record(&desk).unwrap().last_used_ms, NOW - 10_000);"; crates/mu-server/src/presence/tests.rs:188 — "assert_eq!(rig.record(&desk).unwrap().last_used_ms, 0);"; crates/mu-server/src/presence/tests.rs:190 — "assert_eq!(rig.record(&desk).unwrap().last_used_ms, NOW);" |  | 3 |
| The connection identifies a paired device | MET | crates/mu-server/src/presence/api.rs:94 — "Some(hash) => Key::Paired(hash),"; crates/mu-server/tests/devices.rs:985 — "assert_eq!(message.records.len(), 1);"; crates/mu-server/tests/devices.rs:1002 — "assert_eq!(shown, [("laptop", true, true), ("laptop", false, true)]);"; crates/mu-server/tests/devices.rs:1020 — "assert_eq!(shown, [("tablet", Some("alpha/aria"))]);"; crates/mu-server/tests/presence.rs:376 — "assert!(message.contains("My Laptop"), "{message}");" |  | 3 |
| A read position only goes forward | MET | crates/mu-server/src/presence.rs:526 — ".map_or(has_room, \|position\| position.seq < to.seq);"; crates/mu-server/src/presence/tests.rs:221 — "assert_eq!(rig.position(&laptop, ARIA, "main"), Some(80));"; crates/mu-server/src/presence/tests.rs:230 — "assert_eq!(rig.position(&Owner::Device(desk), ARIA, "main"), Some(100));" |  | 3 |
| The server ignores a position that it cannot use | MET | crates/mu-server/src/presence.rs:507 — "if seq == 0 \|\| seq > last \|\| !(known.has_world)(&world) {"; crates/mu-server/src/presence.rs:501 — "if report.journal != Some(self.journal) {"; crates/mu-server/src/presence/tests.rs:210 — "assert_eq!(rig.current_world(&desk), None);"; crates/mu-server/src/presence/tests.rs:240 — "assert_eq!(rig.position(&Owner::Person, BRYN, "main"), None);"; crates/mu-server/src/presence/tests.rs:248 — "assert_eq!(rig.person("main"), Some(50));"; crates/mu-server/src/presence/tests.rs:249 — "assert_eq!(rig.person("chat"), None);"; crates/mu-server/src/presence/tests.rs:261 — "assert_eq!(rig.person("main"), None);" |  | 3 |
| A world has the positions of at most 256 streams | MET | crates/mu-server/src/presence.rs:25 — "const STREAMS_MAX: usize = 256;"; crates/mu-server/src/presence.rs:523 — "let has_room = streams.len() < STREAMS_MAX;"; crates/mu-server/src/presence/api.rs:129 — "let stream = StreamName::new(&position.stream).ok()?;"; crates/mu-server/src/presence/tests.rs:276 — "assert_eq!(rig.position(&owner, ARIA, "s256"), None, "{owner:?}");" |  | 3 |
| WatchPresence gives the records and the positions | PARTIAL | crates/mu-server/src/presence/api.rs:159 — "let snapshot = presence.snapshot(last.map(\|(seen, _)\| seen));"; crates/mu-server/tests/presence.rs:326 — "assert_eq!(message.positions, [position(ARIA, "main", 10)]);"; crates/mu-server/tests/presence.rs:345 — "assert!(read < 100, "{read} messages for 1000 reports");"; crates/mu-server/tests/presence.rs:363 — "assert_eq!(reader.next().await.records, []);"; crates/mu-server/tests/devices.rs:1029 — "reader.until(\|message\| holds(message, "desk", true)).await;" | The code does what the requirement states. The scenario `A caller with the scope read` says that the device gets the positions of the person, and no test reads a position on the stream of a device with the scope `read`. `a_device_with_the_scope_read_reports_nothing` reads only the record `desk` there, and reads the positions on the Unix socket. See ver-1. The other three scenarios have a full test. | 3 |
| The presence survives a restart | MET | crates/mu-server/src/presence.rs:382 — "let result = store::write(&path, &mut file, &changes);"; crates/mu-server/src/presence.rs:29 — "const WRITE_WAIT: Duration = Duration::from_millis(750);"; crates/mu-server/tests/presence.rs:408 — "assert_eq!(mode & 0o777, 0o600);"; crates/mu-server/tests/presence.rs:412 — "assert_eq!(state.positions(), ["alpha/aria main 10"]);"; crates/mu-server/tests/presence.rs:472 — "assert_eq!(server.state().await.positions(), ["alpha/aria main 10"]);"; crates/mu-server/tests/presence.rs:488 — "assert!(!home.file().exists());"; crates/mu-server/tests/presence.rs:504 — "assert_eq!(names, [""; 0]);"; crates/mu-server/src/presence/tests.rs:386 — "assert_eq!(logs.with("cannot keep the presence").len(), 1);" |  | 3 |
| A presence file that the server cannot use | MET | crates/mu-server/src/presence.rs:213 — "tracing::warn!("the presence of the devices stays in memory: {error}");"; crates/mu-server/tests/presence.rs:518 — "assert_eq!(fs::read(home.file()).unwrap(), bytes);"; crates/mu-server/tests/presence.rs:525 — "assert_eq!(warnings, 1, "{}", log.text());" |  | 3 |
| The positions belong to one journal | MET | crates/mu-server/src/presence.rs:571 — ".filter(\|(.., position)\| is_other \|\| position.seq > last)"; crates/mu-server/src/serve.rs:138 — "let (presence, saver) = Presence::open(presence_file, journal.as_ref(), paired.as_ref());"; crates/mu-server/src/service.rs:2023 — "self.presence.follow(self.portal.journal().as_ref());"; crates/mu-server/tests/presence.rs:599 — "assert_eq!(state.positions(), [""; 0]);"; crates/mu-server/tests/presence.rs:630 — "assert_eq!(server.state().await.positions(), ["alpha/aria main 60"]);"; crates/mu-server/tests/presence.rs:648 — "assert_eq!(message.journal_id, id);" |  | 3 |
| A renamed world keeps its positions | MET | crates/mu-server/src/presence.rs:607 — "positions.insert(new.clone(), moved);"; crates/mu-server/src/service.rs:1749 — "presence.rename(&names.0, &names.1);"; crates/mu-server/tests/presence.rs:707 — "assert_eq!(state.positions(), ["alpha/aria main 10"]);"; crates/mu-server/tests/presence.rs:714 — "assert_eq!(message.positions, [position(ANN, "main", 10)]);"; crates/mu-server/tests/presence.rs:733 — "assert_eq!(worlds, [("attic", Some(ANN)), ("desk", Some(ANN))]);" |  | 3 |
| A revoke removes the record of the device | PARTIAL | crates/mu-server/src/devices/api.rs:124 — "presence.remove_device(hash);"; crates/mu-server/src/presence.rs:226 — ".filter(\|key\| matches!(key, Key::Paired(hash) if !paired.contains(hash)))"; crates/mu-server/src/serve.rs:137 — "let paired = devices.keys().ok();"; crates/mu-server/tests/devices.rs:1086 — "assert_eq!(message.records, []);"; crates/mu-server/tests/presence.rs:684 — "assert_eq!(stored(&home, RECORDS), Some(1));"; crates/mu-server/tests/devices.rs:1106 — "revoke.abort();" | The code holds for the whole sentence and each scenario. The scenario 'A caller that leaves during the revoke' has no test that fails without its behavior: a_revoke_whose_caller_leaves aborts the caller only after the server removed the record, so it also passes with no task of its own for the revoke (ver-1). | 3 |
| mu device forget removes records of the host | MET | crates/mu-cli/src/device_verb.rs:176 — "device.on_host && !device.attached"; crates/mu-cli/src/device_verb.rs:123 — "let _ = writeln!(text, "{name}: forgotten");"; crates/mu-server/src/presence.rs:329 — "!is_attached && inner.remove(&key)"; crates/mu-cli/tests/presence.rs:252 — "assert_eq!(out, "test-1: forgotten\\ntest-2: forgotten\\n");"; crates/mu-cli/tests/presence.rs:261 — "assert_eq!(out, "test-1: forgotten\\n");"; crates/mu-cli/tests/presence.rs:281 — "assert_eq!(names(&client).await, ["desk", "laptop"]);"; crates/mu-cli/tests/presence.rs:287 — "forget(&server, &["--yes"], 2).await;"; crates/mu-cli/tests/presence.rs:294 — "forget(&server, &["test-*", "--all", "--yes"], 2).await;" |  | 3 |
| mu device forget asks first | MET | crates/mu-cli/src/device_verb.rs:159 — "if !args.yes && !is_wanted(&found).await {"; crates/mu-cli/src/device_verb.rs:217 — "crate::report(&format_args!("{name:width$}  {}", presence(device, &zone)));"; crates/mu-cli/src/password.rs:105 — "matches!(answer, "y" \| "yes")"; crates/mu-cli/tests/presence.rs:305 — "assert!(text.contains("Forget this device? [y/N]"), "{text}");"; crates/mu-cli/tests/presence.rs:315 — "assert_eq!(names(&client).await, ["test-1"]);"; crates/mu-cli/tests/presence.rs:325 — "assert!(text.contains("Forget these 2 devices? [y/N]"), "{text}");" |  | 3 |
| mu device forget names what it cannot remove | MET | crates/mu-cli/src/device_verb.rs:196 — "format!("{name}: a paired device stays, and mu device revoke {name} removes it")"; crates/mu-cli/src/device_verb.rs:126 — "if stays { ExitCode::from(1) } else { printed }"; crates/mu-server/src/presence.rs:327 — "let is_attached = inner.clients.values().any(\|client\| client.key == key);"; crates/mu-cli/tests/presence.rs:335 — "assert!(err.contains("desk") && err.contains("attached"), "{err}");"; crates/mu-cli/tests/presence.rs:344 — "assert!(err.contains("mu device revoke laptop"), "{err}");"; crates/mu-cli/tests/presence.rs:352 — "assert!(err.contains("attic"), "{err}");"; crates/mu-cli/tests/presence.rs:360 — "assert_eq!(out, "test-1: forgotten\\n");"; crates/mu-cli/tests/presence.rs:373 — "assert!(text.contains("test-1: a client is attached"), "{text}");" |  | 3 |
| Metrics of the presence | MET | crates/mu-server/src/presence.rs:409 — ""monotonic_counter.mu.presence.reports" = 1_u64,"; crates/mu-server/src/presence.rs:428 — ""gauge.mu.presence.attached" = self.clients.len() as u64,"; crates/mu-server/tests/presence.rs:776 — "assert_eq!(log.last("gauge.mu.presence.attached="), "1");"; crates/mu-server/tests/presence.rs:777 — "assert_eq!(log.count(reports), 4);" |  | 3 |
| The span of a report ends early | MET | crates/mu-server/src/presence/api.rs:47 — "let first = traced(ctx, async {"; crates/mu-server/src/presence/api.rs:55 — "while let Some(report) = next(api, &mut requests).await? {"; crates/mu-server/src/service.rs:699 — "span.record("rpc.connect_rpc.error_code", error.code.as_str());"; crates/mu-cli/tests/telemetry.rs:1541 — "assert!(report.end_time_unix_nano <= send.start_time_unix_nano);"; crates/mu-cli/tests/telemetry.rs:1554 — "assert!(!is_error(&one_span(&collector, REPORT)));"; crates/mu-cli/tests/telemetry.rs:1579 — "assert_eq!(code.as_deref(), Some("invalid_argument"));" |  | 3 |
| The telemetry holds no presence | MET | crates/mu-server/src/service.rs:679 — "mu.device = caller.and_then(Caller::device),"; crates/mu-server/src/access.rs:124 — "self.device.as_ref().map(\|(name, _)\| name.as_str())"; crates/mu-cli/tests/telemetry.rs:1608 — "assert_eq!(attribute(&report, "mu.world"), None);"; crates/mu-cli/tests/telemetry.rs:1612 — "assert!(!has_word(&export, word), "the export holds {word}");"; crates/mu-server/tests/presence.rs:799 — "assert!(!words.any(\|word\| word == "4711"), "{text}");" |  | 3 |
| The client reads the focus of its window | PARTIAL | crates/mu-tui/src/run.rs:130 — "screen::report_focus(terminal.backend_mut(), &restore)?;"; crates/mu-tui/src/screen.rs:250 — "DecPrivateModeCode::FocusTracking,"; crates/mu-tui/src/update.rs:282 — "TermEvent::FocusIn => {"; crates/mu-tui/tests/screen.rs:114 — "mu_tui::screen::report_focus(&mut out, &restore).unwrap();"; crates/mu-tui/tests/update.rs:5936 — "assert_eq!(used_at(1_000, TermEvent::FocusIn), 1_000);"; crates/mu-cli/tests/presence.rs:129 — "wait_tabs(&laptop, "alpha/aria* [beta/bryn]").await;" | The code holds. The scenario `The mode of the terminal` has no test that fails without its behavior: `the_focus_report_goes_on_and_off` calls `report_focus` itself, and the tests of the built client send the focus bytes without a check that the client asked for them. If the call at `crates/mu-tui/src/run.rs:130` goes, each test still passes and no terminal reports its focus. Add a test like `bracketed_paste_at_the_start_and_at_exit` of `crates/mu-cli/tests/client.rs` that reads `ESC [ ? 1004 h` after the start and `ESC [ ? 1004 l` after the quit. | 3 |
| Only a drawn pane at its newest row counts | PARTIAL | crates/mu-tui/src/view.rs:1063 — "if state.anchor().is_none() && !area.is_empty() {"; crates/mu-tui/src/model.rs:710 — "self.core.shows(self.told.clone());"; crates/mu-tui/tests/update.rs:6016 — "assert_eq!(client.position("main"), Some(30));"; crates/mu-tui/tests/update.rs:6036 — "assert_eq!(positions(&client), (Some(1), None));"; crates/mu-cli/tests/presence.rs:186 — "assert!(position(&server, "alpha/aria", "main").await < seq);" | Both scenarios hold and have tests. The code breaks the sentence "The client SHALL count a pane as visible for the read positions only if the last frame drew the pane". Input: the search view is open over the pane of `alpha/aria`, and the game sends a line. The pane is not on the screen, and D10 says that it is not drawn, but the client counts it as visible and reports the line as seen. See ver-1. | 3 |
| The tab of a world marks unseen news | MET | crates/mu-model/src/state.rs:432 — "self.focused() != Some(world) && self.sight.has_news(world)"; crates/mu-model/src/server.rs:317 — "let news = lost \|\| self.is_news(index, event, streams, keys);"; crates/mu-tui/tests/app.rs:501 — "assert_eq!(top(&mut app), "[alpha/aria] beta/bryn*");"; crates/mu-tui/tests/app.rs:2962 — "assert_eq!(top(&mut app), "[alpha/aria] beta/bryn");"; crates/mu-cli/tests/presence.rs:96 — "wait_tabs(&desk, "[alpha/aria] beta/bryn").await;"; crates/mu-cli/tests/presence.rs:119 — "wait_tabs(&client, "[alpha/aria] beta/bryn").await;" |  | 3 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| A caller with the scope read | crates/mu-server/src/access/tests.rs: each_call_has_the_scope_of_the_spec | covered | pass | 3 |
| A caller with the scope play | crates/mu-server/src/access/tests.rs: each_call_has_the_scope_of_the_spec | covered | pass | 3 |
| A play call with the scope read | crates/mu-server/src/access/tests.rs: each_call_has_the_scope_of_the_spec | covered | pass | 3 |
| A device with the scope owner | crates/mu-server/src/access/tests.rs: no_device_can_manage_devices | covered | pass | 3 |
| A device with a lower scope | crates/mu-server/src/access/tests.rs: no_device_can_manage_devices | covered | pass | 3 |
| The Unix socket | crates/mu-server/src/access/tests.rs: the_unix_socket_can_list_devices | covered | pass | 3 |
| The defaults | crates/mu-cli/tests/config_store.rs: the_defaults_of_seen | covered | pass | 3 |
| One field for one device | crates/mu-cli/tests/config_store.rs: one_field_of_seen_for_one_device | covered | pass | 3 |
| The lowest and the highest number | crates/mu-cli/tests/config_store.rs: the_lowest_and_the_highest_number_of_seen | covered | pass | 3 |
| A number below 0 | crates/mu-cli/tests/config_store.rs: a_number_of_seen_below_0 | covered | pass | 3 |
| A number that is too high | crates/mu-cli/tests/config_store.rs: a_number_of_seen_that_is_too_high | covered | pass | 3 |
| An unknown field of seen | crates/mu-cli/tests/config_store.rs: an_unknown_field_of_seen | covered | pass | 3 |
| A reload | crates/mu-model/tests/presence.rs: a_reload_that_turns_a_rule_off | covered | pass | 3 |
| A server table | crates/mu-cli/tests/config_store.rs: a_server_table | covered | pass | 3 |
| An unknown field | crates/mu-cli/tests/config_store.rs: an_unknown_field | covered | pass | 3 |
| Not TOML | crates/mu-cli/tests/config_store.rs: not_toml | covered | pass | 3 |
| A file that cannot be read | crates/mu-cli/tests/config_store.rs: a_file_that_cannot_be_read | covered | pass | 3 |
| The three new fields | crates/mu-cli/tests/config_store.rs: the_three_new_fields | covered | pass | 3 |
| A layout table | crates/mu-cli/tests/config_store.rs: a_layout_table | covered | pass | 3 |
| An unknown field of tabs | crates/mu-cli/tests/config_store.rs: an_unknown_field_of_tabs | covered | pass | 3 |
| A world layouts table | crates/mu-cli/tests/config_store.rs: a_world_layouts_table | covered | pass | 3 |
| A visible pane | crates/mu-model/tests/presence.rs: a_visible_pane | covered | pass | 3 |
| A pane that is scrolled back | crates/mu-model/tests/presence.rs: a_pane_that_is_scrolled_back | covered | pass | 3 |
| A window with no focus | crates/mu-model/tests/presence.rs: a_window_with_no_focus | covered | pass | 3 |
| A client that nobody uses | crates/mu-model/tests/presence.rs: a_client_that_nobody_uses | covered | pass | 3 |
| Both rules are off | crates/mu-model/tests/presence.rs: both_rules_are_off | covered | pass | 3 |
| A tab of a stream | crates/mu-model/tests/presence.rs: a_tab_of_a_stream | covered | pass | 3 |
| A tab of persons | crates/mu-model/tests/presence.rs: a_tab_of_persons | covered | pass | 3 |
| A prompt and an output of all worlds | crates/mu-model/tests/presence.rs: a_prompt_and_an_output_of_all_worlds | covered | pass | 3 |
| An older line in a hidden output | crates/mu-model/tests/presence.rs: a_position_stops_before_an_unseen_line | covered | pass | 3 |
| Each line is seen | crates/mu-model/tests/presence.rs: each_line_is_seen | covered | pass | 3 |
| A typed text | crates/mu-model/tests/presence.rs: a_typed_text_moves_no_position | covered | pass | 3 |
| A line that no output shows | crates/mu-model/tests/presence.rs: a_line_that_no_output_shows | covered | pass | 3 |
| The person read the line on another client | crates/mu-model/tests/unseen.rs: the_person_read_the_line_elsewhere | covered | pass | 3 |
| One of two lines | crates/mu-model/tests/unseen.rs: one_of_two_lines | covered | pass | 3 |
| A client that starts | crates/mu-model/tests/unseen.rs: a_core_that_starts_with_positions | covered | pass | 3 |
| Positions that come before the journal | crates/mu-model/tests/unseen.rs: positions_that_come_before_the_journal | covered | pass | 3 |
| Positions that come between two lines of the load | crates/mu-model/tests/unseen.rs: positions_between_two_lines_of_the_load | covered | pass | 3 |
| A text that came back | crates/mu-model/tests/unseen.rs: a_text_that_came_back_keeps_its_mark | covered | pass | 3 |
| A line in a hidden pane | crates/mu-model/tests/unseen.rs: a_visit_reports_no_hidden_line | covered | pass | 3 |
| A line during a visit that nobody saw | crates/mu-model/tests/unseen.rs: a_line_during_a_visit_that_nobody_saw | covered | pass | 3 |
| A layout with no line of the disconnect | crates/mu-model/tests/presence.rs: a_layout_with_no_line_of_the_disconnect | covered | pass | 3 |
| Many lines in one second | crates/mu-client/src/presence.rs: many_lines_make_one_report | covered | pass | 3 |
| Only keys | crates/mu-client/src/presence.rs: only_keys_wait_ten_seconds | covered | pass | 3 |
| Nothing changes | crates/mu-client/src/presence.rs: nothing_goes_out_while_nothing_changes | covered | pass | 3 |
| A new current world | crates/mu-client/src/presence.rs: a_new_world_goes_out_at_once | covered | pass | 3 |
| A device with the scope read | crates/mu-cli/tests/remote.rs: a_client_with_the_scope_read_clears_nothing | covered | pass | 3 |
| A lost connection to the server | crates/mu-model/tests/drive.rs: a_core_reports_again_after_a_loss | covered | pass | 3 |
| A restored journal | crates/mu-model/tests/unseen.rs: another_journal_clears_the_positions | covered | pass | 3 |
| A line in main | crates/mu-model/tests/unseen.rs: a_shown_line_marks | covered | pass | 3 |
| A line of another shown stream | crates/mu-model/tests/unseen.rs: a_shown_line_of_another_stream_marks | covered | pass | 3 |
| A line that no output shows | crates/mu-model/tests/unseen.rs: a_line_that_no_output_shows_does_not_mark | covered | pass | 3 |
| A shown line of a quiet stream | crates/mu-model/tests/unseen.rs: a_shown_line_of_a_quiet_stream_does_not_mark | covered | pass | 3 |
| A line of a quiet stream and a stream that is not quiet | crates/mu-model/tests/unseen.rs: a_line_of_a_quiet_and_a_loud_stream_marks | covered | pass | 3 |
| A line that only an output of all worlds shows | crates/mu-model/tests/unseen.rs: a_line_that_only_an_output_of_all_worlds_shows_marks | covered | pass | 3 |
| A prompt with text | crates/mu-model/tests/unseen.rs: a_prompt_with_text_marks | covered | pass | 3 |
| A prompt that no output shows | crates/mu-model/tests/unseen.rs: a_prompt_that_no_output_shows_does_not_mark | covered | pass | 3 |
| A prompt that only an output of all worlds shows | crates/mu-model/tests/unseen.rs: a_prompt_that_only_an_output_of_all_worlds_shows_does_not_mark | covered | pass | 3 |
| A custom event of a script | crates/mu-model/tests/unseen.rs: a_custom_event_that_an_output_shows_marks | covered | pass | 3 |
| A custom event that no output shows | crates/mu-model/tests/unseen.rs: a_custom_event_that_no_output_shows_does_not_mark | covered | pass | 3 |
| An echo event of a script | crates/mu-model/tests/unseen.rs: the_echo_of_a_script_marks | covered | pass | 3 |
| A line that a visible output of all worlds shows | crates/mu-model/tests/unseen.rs: a_line_that_a_visible_output_of_all_worlds_shows | covered | pass | 3 |
| The connection drops | crates/mu-model/tests/unseen.rs: a_lost_connection_marks | covered | pass | 3 |
| A lost connection that no output shows | crates/mu-model/tests/unseen.rs: a_lost_connection_that_no_output_shows_marks | covered | pass | 3 |
| A list that is older than a connect | crates/mu-model/tests/unseen.rs: a_lost_connection_after_a_list_older_than_a_connect_marks | covered | pass | 3 |
| A failed attempt to reconnect | crates/mu-model/tests/unseen.rs: a_failed_attempt_to_reconnect_does_not_mark | covered | pass | 3 |
| A world that never connected | crates/mu-model/tests/unseen.rs: a_disconnect_of_a_world_that_was_not_connected_does_not_mark | covered | pass | 3 |
| A disconnect that the person saw on another client | crates/mu-model/tests/unseen.rs: a_disconnect_that_the_person_saw_elsewhere | covered | pass | 3 |
| A new binding works without a restart | crates/mu-cli/tests/client.rs: a_new_binding_works_without_a_restart | covered | pass | 3 |
| A reload while the stream is down | crates/mu-cli/tests/client.rs: a_reload_while_the_stream_is_down | covered | pass | 3 |
| A reload across a server restart | crates/mu-cli/tests/client.rs: a_reload_across_a_server_restart | covered | pass | 3 |
| A bad layer after a reload | crates/mu-cli/tests/client.rs: a_bad_layer_after_a_reload | covered | pass | 3 |
| A clients directory that turns unlistable | crates/mu-cli/tests/client.rs: a_clients_directory_that_turns_unlistable | covered | pass | 3 |
| A client on the host | crates/mu-cli/tests/pairing.rs: a_list_shows_a_client_on_the_host | covered | pass | 3 |
| A paired device that never attached | crates/mu-cli/tests/pairing.rs: a_device_that_never_attached | covered | pass | 3 |
| A connected device | crates/mu-cli/tests/pairing.rs: a_list_shows_a_connected_device | covered | pass | 3 |
| No device | crates/mu-cli/tests/pairing.rs: a_list_with_no_device | covered | pass | 3 |
| One name on the host and on a paired device | crates/mu-cli/tests/pairing.rs: one_name_gives_two_lines | covered | pass | 3 |
| A client attaches and leaves | crates/mu-server/tests/presence.rs: a_client_attaches_and_leaves | covered | pass | 3 |
| Two clients of one device | crates/mu-server/src/presence/tests.rs: two_clients_of_one_device | covered | pass | 3 |
| A client that only reads | crates/mu-server/tests/presence.rs: a_client_that_only_reads | covered | pass | 3 |
| The client that was used last | crates/mu-server/src/presence/tests.rs: the_client_that_was_used_last | covered | pass | 3 |
| The client that was used last leaves | crates/mu-server/src/presence/tests.rs: the_client_that_was_used_last_leaves | covered | pass | 3 |
| A device that left | crates/mu-server/src/presence/tests.rs: a_device_that_left | covered | pass | 3 |
| A client with a wrong clock | crates/mu-server/src/presence/tests.rs: a_client_with_a_wrong_clock | covered | pass | 3 |
| The highest age | crates/mu-server/src/presence/tests.rs: the_highest_age | covered | pass | 3 |
| A paired device that names another one | crates/mu-server/tests/devices.rs: a_paired_device_cannot_name_another_one | covered | pass | 3 |
| One name on the host and on a paired device | crates/mu-server/tests/devices.rs: one_name_on_the_host_and_on_a_device | covered | pass | 3 |
| A pairing with a new name | crates/mu-server/tests/devices.rs: a_pairing_with_a_new_name_keeps_the_record | covered | pass | 3 |
| A bad device name | crates/mu-server/tests/presence.rs: a_bad_device_name_ends_the_call | covered | pass | 3 |
| Two devices | crates/mu-server/src/presence/tests.rs: a_position_only_goes_forward | covered | pass | 3 |
| A lower report of one device | crates/mu-server/src/presence/tests.rs: a_lower_report_of_one_device | covered | pass | 3 |
| A world that another client removed | crates/mu-server/src/presence/tests.rs: a_world_that_another_client_removed | covered | pass | 3 |
| An unknown current world | crates/mu-server/src/presence/tests.rs: an_unknown_current_world | covered | pass | 3 |
| The last event | crates/mu-server/src/presence/tests.rs: the_last_event_and_the_one_after_it | covered | pass | 3 |
| A position past the last event | crates/mu-server/src/presence/tests.rs: the_last_event_and_the_one_after_it | covered | pass | 3 |
| A report about another journal | crates/mu-server/src/presence/tests.rs: a_report_about_another_journal | covered | pass | 3 |
| The 257th stream | crates/mu-server/src/presence/tests.rs: the_257th_stream | covered | pass | 3 |
| A change | crates/mu-server/tests/presence.rs: a_change_reaches_a_reader | covered | pass | 3 |
| A record that went | crates/mu-server/tests/presence.rs: a_reader_learns_that_a_record_went | covered | pass | 3 |
| A slow reader | crates/mu-server/tests/presence.rs: a_slow_reader_gets_the_last_state | covered | pass | 3 |
| A caller with the scope read | crates/mu-server/tests/devices.rs: a_device_with_the_scope_read_reports_nothing | partial | pass | 3 |
| A restart | crates/mu-server/tests/presence.rs: the_presence_after_a_restart | covered | pass | 3 |
| A server that is killed | crates/mu-server/tests/presence.rs: the_presence_after_a_kill | covered | pass | 3 |
| No client yet | crates/mu-server/tests/presence.rs: no_client_makes_no_file | covered | pass | 3 |
| A journal in memory | crates/mu-server/tests/presence.rs: a_memory_journal_makes_no_file | covered | pass | 3 |
| A damaged file | crates/mu-server/tests/presence.rs: a_damaged_presence_file_keeps_its_bytes | covered | pass | 3 |
| A file of a later format | crates/mu-server/tests/presence.rs: a_presence_file_of_a_later_format | covered | pass | 3 |
| A restore of a backup | crates/mu-server/tests/presence.rs: a_restore_clears_the_positions | covered | pass | 3 |
| Another journal at the same path | crates/mu-server/tests/presence.rs: another_journal_at_the_same_path | covered | pass | 3 |
| An old copy of the journal file | crates/mu-server/tests/presence.rs: an_old_copy_of_the_journal | covered | pass | 3 |
| A rename | crates/mu-server/tests/presence.rs: a_renamed_world_keeps_its_positions | covered | pass | 3 |
| The current world of two devices | crates/mu-server/tests/presence.rs: a_renamed_world_is_still_the_current_one | covered | pass | 3 |
| A revoke of an attached device | crates/mu-server/tests/devices.rs: a_revoke_removes_the_record | covered | pass | 3 |
| A caller that leaves during the revoke | crates/mu-server/tests/devices.rs: a_revoke_whose_caller_leaves | partial | pass | 3 |
| A device file that the server cannot read | crates/mu-server/tests/presence.rs: a_device_file_that_does_not_open_keeps_the_records | covered | pass | 3 |
| A pattern | crates/mu-cli/tests/presence.rs: forget_with_a_pattern | covered | pass | 3 |
| One character | crates/mu-cli/tests/presence.rs: forget_with_a_question_mark | covered | pass | 3 |
| Each record of the host | crates/mu-cli/tests/presence.rs: forget_each_client_of_the_host | covered | pass | 3 |
| No pattern and no flag | crates/mu-cli/tests/presence.rs: forget_needs_a_pattern_or_all | covered | pass | 3 |
| A pattern and the flag | crates/mu-cli/tests/presence.rs: forget_takes_no_pattern_with_all | covered | pass | 3 |
| A no | crates/mu-cli/tests/presence.rs: a_no_forgets_nothing | covered | pass | 3 |
| The end of stdin | crates/mu-cli/tests/presence.rs: the_end_of_stdin_forgets_nothing | covered | pass | 3 |
| A yes | crates/mu-cli/tests/presence.rs: a_yes_forgets_the_matches | covered | pass | 3 |
| An attached client | crates/mu-cli/tests/presence.rs: forget_of_an_attached_client | covered | pass | 3 |
| A paired device | crates/mu-cli/tests/presence.rs: forget_names_a_paired_device | covered | pass | 3 |
| An unknown name | crates/mu-cli/tests/presence.rs: forget_of_an_unknown_name | covered | pass | 3 |
| One match goes and one stays | crates/mu-cli/tests/presence.rs: one_match_goes_and_one_stays | covered | pass | 3 |
| A client that attaches during the question | crates/mu-cli/tests/presence.rs: a_client_attaches_during_the_question | covered | pass | 3 |
| Two clients | crates/mu-server/tests/presence.rs: the_metrics_of_the_presence | covered | pass | 3 |
| A client that stays | crates/mu-cli/tests/telemetry.rs: the_span_of_a_report_ends_early | covered | pass | 3 |
| Three reports | crates/mu-cli/tests/telemetry.rs: three_reports_make_one_span | covered | pass | 3 |
| A bad first report | crates/mu-cli/tests/telemetry.rs: a_bad_first_report_marks_its_span | covered | pass | 3 |
| A report in the export | crates/mu-cli/tests/telemetry.rs: a_report_leaves_no_trace_in_the_export | covered | pass | 3 |
| The mode of the terminal | crates/mu-tui/tests/screen.rs: the_focus_report_goes_on_and_off | partial | pass | 3 |
| A window with no focus | crates/mu-cli/tests/presence.rs: a_window_with_no_focus_leaves_the_mark | covered | pass | 3 |
| A terminal that reports nothing | crates/mu-cli/tests/presence.rs: a_terminal_that_reports_nothing | covered | pass | 3 |
| A pane that is scrolled back | crates/mu-cli/tests/presence.rs: a_scrolled_pane_leaves_the_mark | covered | pass | 3 |
| A pane behind another one of its stack | crates/mu-cli/tests/presence.rs: a_pane_behind_another_one | covered | pass | 3 |
| Activity mark | crates/mu-tui/tests/app.rs: activity_mark | covered | pass | 3 |
| An anti-idle line gives no mark | crates/mu-tui/tests/app.rs: an_anti_idle_line_gives_no_mark | covered | pass | 3 |
| An anti-idle line in an output of all worlds gives no mark | crates/mu-tui/tests/app.rs: an_anti_idle_line_in_a_pane_of_all_the_worlds_gives_no_mark | covered | pass | 3 |
| The reply to an anti-idle line gives a mark | crates/mu-tui/tests/app.rs: the_reply_to_an_anti_idle_line_gives_a_mark | covered | pass | 3 |
| An anti-idle line keeps a mark | crates/mu-tui/tests/app.rs: an_anti_idle_line_keeps_a_mark | covered | pass | 3 |
| A hidden echo gives no mark | crates/mu-tui/tests/app.rs: a_hidden_echo_gives_no_mark | covered | pass | 3 |
| A second screen | crates/mu-cli/tests/presence.rs: a_second_screen_loses_the_mark | covered | pass | 3 |
| A client that starts again | crates/mu-cli/tests/presence.rs: a_client_that_starts_again | covered | pass | 3 |

### Not run

None.

## Verification runs

- exit 0: `openspec validate presence --strict` (round 3)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/access/)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/presence/)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --test presence --locked` (round 3)
- exit 0: `cargo nextest run -p mu-server --test devices --locked` (round 3)
- exit 0: `cargo nextest run -p mu-server --locked -E 'test(/presence/) or binary(presence)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked` (round 3)
- exit 0: `cargo nextest run -p mu-model --test presence --locked` (round 3)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked` (round 3)
- exit 0: `cargo nextest run -p mu-client -p mu-model --locked -E 'test(/presence/) or binary(drive)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --locked` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test presence --locked` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test remote --test client --locked` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test pairing --locked` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test presence --test pairing --locked` (round 3)
- exit 0: `cargo nextest run -p mu-cli -p mu-server --test telemetry --test presence --locked` (round 3)
- exit 0: `mise run docs:check` (round 3)
- exit 0: `pnpm --dir docs model:check` (round 3)
- exit 0: `PR_TITLE="feat: share what you saw between your clients" mise run lint:change-note` (round 3)
- exit 0: `mise run check` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_bad_layer_after_a_reload)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_clients_directory_that_turns_unlistable)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_new_binding_works_without_a_restart)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_reload_across_a_server_restart)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_reload_while_the_stream_is_down)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_file_that_cannot_be_read)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_layout_table)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_number_of_seen_below_0)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_number_of_seen_that_is_too_high)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_server_table)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=a_world_layouts_table)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=an_unknown_field)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=an_unknown_field_of_seen)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=an_unknown_field_of_tabs)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=not_toml)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=one_field_of_seen_for_one_device)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_defaults_of_seen)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_lowest_and_the_highest_number_of_seen)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test config_store --locked -E 'test(=the_three_new_fields)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test pairing --locked -E 'test(=a_device_that_never_attached)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test pairing --locked -E 'test(=a_list_shows_a_client_on_the_host)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test pairing --locked -E 'test(=a_list_shows_a_connected_device)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test pairing --locked -E 'test(=a_list_with_no_device)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test pairing --locked -E 'test(=one_name_gives_two_lines)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test presence --locked -E 'test(=a_client_attaches_during_the_question)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test presence --locked -E 'test(=a_client_that_starts_again)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test presence --locked -E 'test(=a_no_forgets_nothing)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test presence --locked -E 'test(=a_pane_behind_another_one)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test presence --locked -E 'test(=a_scrolled_pane_leaves_the_mark)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test presence --locked -E 'test(=a_second_screen_loses_the_mark)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test presence --locked -E 'test(=a_terminal_that_reports_nothing)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test presence --locked -E 'test(=a_window_with_no_focus_leaves_the_mark)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test presence --locked -E 'test(=a_yes_forgets_the_matches)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test presence --locked -E 'test(=forget_each_client_of_the_host)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test presence --locked -E 'test(=forget_names_a_paired_device)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test presence --locked -E 'test(=forget_needs_a_pattern_or_all)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test presence --locked -E 'test(=forget_of_an_attached_client)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test presence --locked -E 'test(=forget_of_an_unknown_name)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test presence --locked -E 'test(=forget_takes_no_pattern_with_all)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test presence --locked -E 'test(=forget_with_a_pattern)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test presence --locked -E 'test(=forget_with_a_question_mark)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test presence --locked -E 'test(=one_match_goes_and_one_stays)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test presence --locked -E 'test(=the_end_of_stdin_forgets_nothing)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test remote --locked -E 'test(=a_client_with_the_scope_read_clears_nothing)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=a_bad_first_report_marks_its_span)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=a_report_leaves_no_trace_in_the_export)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=the_span_of_a_report_ends_early)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test telemetry --locked -E 'test(=three_reports_make_one_span)'` (round 3)
- exit 0: `cargo nextest run -p mu-client --lib --locked -E 'test(/(^|::)a_new_world_goes_out_at_once$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-client --lib --locked -E 'test(/(^|::)many_lines_make_one_report$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-client --lib --locked -E 'test(/(^|::)nothing_goes_out_while_nothing_changes$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-client --lib --locked -E 'test(/(^|::)only_keys_wait_ten_seconds$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test drive --locked -E 'test(=a_core_reports_again_after_a_loss)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test presence --locked -E 'test(=a_client_that_nobody_uses)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test presence --locked -E 'test(=a_layout_with_no_line_of_the_disconnect)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test presence --locked -E 'test(=a_line_that_no_output_shows)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test presence --locked -E 'test(=a_pane_that_is_scrolled_back)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test presence --locked -E 'test(=a_position_stops_before_an_unseen_line)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test presence --locked -E 'test(=a_prompt_and_an_output_of_all_worlds)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test presence --locked -E 'test(=a_reload_that_turns_a_rule_off)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test presence --locked -E 'test(=a_tab_of_a_stream)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test presence --locked -E 'test(=a_tab_of_persons)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test presence --locked -E 'test(=a_typed_text_moves_no_position)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test presence --locked -E 'test(=a_visible_pane)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test presence --locked -E 'test(=a_window_with_no_focus)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test presence --locked -E 'test(=both_rules_are_off)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test presence --locked -E 'test(=each_line_is_seen)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_core_that_starts_with_positions)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_custom_event_that_an_output_shows_marks)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_custom_event_that_no_output_shows_does_not_mark)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_disconnect_of_a_world_that_was_not_connected_does_not_mark)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_disconnect_that_the_person_saw_elsewhere)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_failed_attempt_to_reconnect_does_not_mark)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_line_during_a_visit_that_nobody_saw)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_line_of_a_quiet_and_a_loud_stream_marks)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_line_that_a_visible_output_of_all_worlds_shows)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_line_that_no_output_shows_does_not_mark)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_line_that_only_an_output_of_all_worlds_shows_marks)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_lost_connection_after_a_list_older_than_a_connect_marks)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_lost_connection_marks)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_lost_connection_that_no_output_shows_marks)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_prompt_that_no_output_shows_does_not_mark)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_prompt_that_only_an_output_of_all_worlds_shows_does_not_mark)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_prompt_with_text_marks)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_shown_line_marks)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_shown_line_of_a_quiet_stream_does_not_mark)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_shown_line_of_another_stream_marks)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_text_that_came_back_keeps_its_mark)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=a_visit_reports_no_hidden_line)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=another_journal_clears_the_positions)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=one_of_two_lines)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=positions_between_two_lines_of_the_load)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=positions_that_come_before_the_journal)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=the_echo_of_a_script_marks)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test unseen --locked -E 'test(=the_person_read_the_line_elsewhere)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --test devices --locked -E 'test(=a_device_with_the_scope_read_reports_nothing)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --test devices --locked -E 'test(=a_paired_device_cannot_name_another_one)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --test devices --locked -E 'test(=a_pairing_with_a_new_name_keeps_the_record)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --test devices --locked -E 'test(=a_revoke_removes_the_record)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --test devices --locked -E 'test(=a_revoke_whose_caller_leaves)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --test devices --locked -E 'test(=one_name_on_the_host_and_on_a_device)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=a_bad_device_name_ends_the_call)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=a_change_reaches_a_reader)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=a_client_attaches_and_leaves)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=a_client_that_only_reads)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=a_damaged_presence_file_keeps_its_bytes)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=a_device_file_that_does_not_open_keeps_the_records)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=a_memory_journal_makes_no_file)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=a_presence_file_of_a_later_format)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=a_reader_learns_that_a_record_went)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=a_renamed_world_is_still_the_current_one)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=a_renamed_world_keeps_its_positions)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=a_restore_clears_the_positions)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=a_slow_reader_gets_the_last_state)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=an_old_copy_of_the_journal)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=another_journal_at_the_same_path)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=no_client_makes_no_file)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=the_metrics_of_the_presence)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=the_presence_after_a_kill)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --test presence --locked -E 'test(=the_presence_after_a_restart)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)a_client_with_a_wrong_clock$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)a_device_that_left$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)a_lower_report_of_one_device$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)a_position_only_goes_forward$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)a_report_about_another_journal$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)a_world_that_another_client_removed$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)an_unknown_current_world$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)each_call_has_the_scope_of_the_spec$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)no_device_can_manage_devices$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)the_257th_stream$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)the_client_that_was_used_last$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)the_client_that_was_used_last_leaves$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)the_highest_age$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)the_last_event_and_the_one_after_it$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)the_unix_socket_can_list_devices$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-server --lib --locked -E 'test(/(^|::)two_clients_of_one_device$/)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_hidden_echo_gives_no_mark)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=activity_mark)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_anti_idle_line_gives_no_mark)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_anti_idle_line_in_a_pane_of_all_the_worlds_gives_no_mark)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_anti_idle_line_keeps_a_mark)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_reply_to_an_anti_idle_line_gives_a_mark)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test screen --locked -E 'test(=the_focus_report_goes_on_and_off)'` (round 3)

## Dropped

None.

## Lens notes

- verify: Batch 1 read each read check of tasks 7.1 to 7.7 against its document at head. Each document makes its statement.
- verify: Task 8.1 is this review, so it gets no open-task finding.
- verify: Batch 1 compared the code with D2 and with the parts of D3 and D4 in access.rs, presence/api.rs and devices/api.rs. The other decisions and the tests of the other requirements belong to the other batches.
- verify: Decision D11 holds in the code: the layers merge field by field, the reply carries both values, mu config show prints each with its source, and a new configuration starts a look.
- verify: Task 8.1 is this review, so it is no open-task finding. Another batch can raise task 8.2 too, because the rule of the open tasks names no batch.
- verify: The tests of the table seen wait for the serving line of the server and then make one call, so no wait of them is unproven.
- verify: Task 8.2 of tasks.md is open. The operationGuidance of apply.json puts the suite review after this review passes, so this batch raises no open-task finding for it. Task 8.1 is this review.
- verify: The first report of a call that opens again can come 100 ms after the report before. The requirement The core goes on with no presence asks for the waits of the event stream there, so the limit of one report each second holds within one call.
- verify: The reports also end when the server does not accept the client. The event stream ends then too, and the client connects no more.
- verify: unlisted-edge: a tab of a stream shows no prompt, so a prompt in that stream stays unseen while only such a tab is in front, and the position of the stream stops before the prompt. The tab all or a use of it clears this.
- verify: only_keys_wait_ten_seconds changes the time of the last use in one burst at the start, not one time each second. It would not catch a wait that starts again with each key.
- verify: The property no_position_passes_an_unseen_line gives the core no position of the person and no prompt.
- verify: The operation guidance in apply.json puts the suite review after this review passes, so ver-1 is an open task by the letter of the rule and not a fault in the code. The controller can decide on that order.
- verify: This batch read the decisions D7 and D8 against the core. The other decisions belong to the requirements of the other batches.
- verify: This batch read the code and the tests of its one requirement, the parts of D9 and D11 that its code path changed (the generic watch, the rules of [seen] in the applied configuration), and crates/mu-server/src/presence.rs for D1. It did not check the other decisions, the invariants or the tests of the other requirements, which belong to the other batches.
- verify: The sentence that the server keeps no state about a client is gone from the delta spec. It stays in openspec/specs/config-store/spec.md until the archive syncs it.
- verify: a_list_shows_a_connected_device attaches with report_presence of the client library over iroh, and not with a running mu client. The list reads the same record in both cases.
- verify: a_list_shows_a_client_on_the_host checks the form of the date and time, and not that the zone is the local one. The scenario asks only for `last used`, and the code uses TimeZone::system().
- verify: In one_name_gives_two_lines, the last wait of `left` is true at once, because the paired laptop is not attached. The test reads only the name and the scope, so this order cannot make it fail.
- verify: Task 8.2 (the suite review) is open. The operationGuidance of apply.json puts it after this review passes, and no requirement of this batch depends on it, so it is a note here and no open-task finding.
- verify: the_257th_stream fills the world with STREAMS_MAX streams of the production code, so it also passes with a lower limit than 256. The assertions fail with no limit or a higher one.
- verify: unlisted-edge: with a device file that does not open, WatchPresence leaves out each record of a paired device, because the record has no name then (`named` in crates/mu-server/src/presence/api.rs).
- verify: unlisted-edge: a report that comes while a rename has the world out of the engine loses its position of that world and its current world, because the server does not have the world at that time.
- verify: No test sends a report with a bad stream name or a bad world id. The code drops both in `report_of` of crates/mu-server/src/presence/api.rs, and no scenario asks for it.
- verify: ver-1 comes from a read of the test, the server and the pinned sources of tokio, hyper, h2 and axum. Nobody ran the test without the spawn in this review. That one run confirms or refutes the finding.
- verify: a_rename_whose_caller_leaves in crates/mu-server/tests/presence.rs has a similar form. Its requirement is in another batch, so this batch did not judge it.
- verify: Task 8.2 is open. It runs suite-review, which the operation guidance of apply.json puts after this review passes, and it covers no requirement. So this batch writes no open-task finding for it. Task 8.1 is this review.
- verify: The binary writes its log to stderr at the level warn and has no setting for debug. So the debug part of the scenario 'A report in the export' is proven by a_report_leaves_no_trace_in_the_log in crates/mu-server/tests/presence.rs, and not by the test that task 6.1 names.
- verify: A paired device with the scope read that calls ReportPresence still gives the warning of the access check with its name. The telemetry spec asks for that warning, and it holds no value of the report, so it is no line of the presence.
- verify: Task 8.2 is open. It is the suite review, and the operation guidance of apply.json puts it after this review passes, so this envelope has no open-task finding for it. Task 8.1 is this review.
- verify: Batch 10 read no read check of tasks.md, because batch 1 reads them.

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
| R-16 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","8. Reviews and checks"],"- [ ] 8.2 Run /sb-agent-skills:suite-review on the branch, and fix or triage each blocker and major finding."] | fixed | e287e02e63f77da5864b2340a13c3fc64217f462 | 3 |  |  | ver-1.1: Task 8.2 is not done. It is the suite review of the branch, so the exception for this review and the archive does not cover it. openspec/config.yaml puts that review after this one passes, so the task cannot be done before this review.; ver-8.2: Task 8.2 is not done: '8.2 Run /sb-agent-skills:suite-review on the branch, and fix or triage each blocker and major finding.' Its command mise run check passed in the verification runs, so only the suite review is left. The operation guidance of the project puts that review after this one. |
| R-17 | 3 | 3 | blocker | in-change | wrong-behaviour | ["path","crates/mu-tui/src/view.rs",1063] | fixed | 24f17e55c9f6a1dba3c504920854df0847b5dc67 | 3 |  | severity? should-fix 0.80 | An output pane that the open search view covers still counts as visible. `draw_output` adds it to `at_newest`, and `draw_modal` then clears the same cells and draws the search view over them. Nothing removes the pane from the list, so `tell_shown` gives it to the core. A line that comes while the person reads the search view counts as seen, and its mark goes on each other client. D10 says that such a pane is not drawn. |
| R-18 | 3 | 3 | blocker | in-change | false-test | ["path","crates/mu-cli/tests/presence.rs",177] | fixed | 0d995e59fcf9346fb6c846663708ddff1d0a2be7 | 3 |  |  | `a_scrolled_pane_leaves_the_mark` waits until the terminal shows the older page, but the next step needs the core of `desk` to have the new list of panes. The client writes the frame first and calls `tell_shown` after it, and the driver feeds the core on another thread. Failing order: the frame reaches the terminal, the thread of the loop is preempted, the test sends `hello`, the driver gives that line to the core with the old list, the line of `main` counts as seen, and then `tell_shown` runs. The position is then not below `seq`, with correct code. |
| R-19 | 3 | 3 | blocker | in-change | false-test | ["path","crates/mu-cli/tests/presence.rs",58] | fixed | 0d995e59fcf9346fb6c846663708ddff1d0a2be7 | 3 |  |  | The helper `two_screens` waits until the top row of `laptop` shows `[beta/bryn]`, but its callers need the core of `laptop` to no longer have the pane of `alpha/aria` in its list. That list changes in `tell_shown`, after the frame is on the terminal. Failing order: the frame of `laptop` reaches the terminal, its loop thread is preempted, the test types into `desk` and sends a line to `alpha/aria`, and the driver of `laptop` gives the line to the core with the old list. `laptop` then reports the line as seen, so `alpha/aria*` never shows, with correct code. |
| R-20 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","8. Reviews and checks"],"8.2 Run /sb-agent-skills:suite-review on the branch, and fix or triage each blocker and major finding."] | fixed | e287e02e63f77da5864b2340a13c3fc64217f462 | 3 |  |  | ver-2.1: Task 8.2 is not done: the suite review of the branch has no result yet. The operation guidance of apply.json puts it after this review passes, so its place in the order is the only reason that it is open.; ver-4.1: Task 8.2 is not done: the suite review of the branch has no recorded end. It is no proof task, and its step is neither this review nor the archive. |
| R-21 | 3 | 3 | blocker | deviates-design | unmet-requirement | ["path","crates/mu-model/src/state/sight.rs",70] | fixed | b7548aa1026ea11220ccf2ff818f0e9dbdbf2d24 | 3 |  | scope? in-change 0.82; severity? should-fix 0.72 | After a position of the person covers only a part of an entry, the core takes the next number as its first unseen event, although no unseen line has that number. The reported position is then lower than the requirement states, so a line that this client showed stays uncovered. |
| R-22 | 3 | 3 | blocker | in-change | false-test | ["path","crates/mu-cli/tests/pairing.rs",671] | fixed | 5b47d816ba472b180177e3b702c180b546cf8e25 | 3 |  |  | The new column of the current world moved the key hash of mu device list from index 4 to index 5. The test one_key_for_two_servers still compares index 4, which is now the current world. Laptop never attached on either server, so it compares `-` with `-` and passes also when the two servers show different hashes. No other test compares the hash of two lists. |
| R-23 | 3 | 3 | blocker | in-change | false-test | ["path","crates/mu-server/tests/devices.rs",1101] | fixed | 0d995e59fcf9346fb6c846663708ddff1d0a2be7 | 3 |  |  | a_revoke_whose_caller_leaves still passes when revoke_device awaits the two steps inline with no tokio::spawn. The test does not hold the connection open. All tasks share one thread, and the connection task ends in the same run of the scheduler that removed the device. So remove_device runs before the test sees the device gone and aborts the caller. The abort then needs a RST_STREAM over the socket, which comes later still. The inline handler gives the same result, so the GIVEN 'its connection needs a moment to end' never holds. |
| R-24 | 3 | 3 | blocker | in-change | false-test | ["path","crates/mu-cli/tests/telemetry.rs",1536] | fixed | 0d995e59fcf9346fb6c846663708ddff1d0a2be7 | 3 |  |  | `the_span_of_a_report_ends_early` waits only until `ListDevices` shows the record as attached. The next step needs the ended span of the report, which `traced` holds and not the presence state. The server runs on a runtime with several threads. Order that fails with correct code: worker A attaches the client and releases the lock of the presence, and the OS pauses it before `traced` drops the span. Worker B answers `ListDevices`, the test calls `Send`, and the span of `Send` starts. Worker A then goes on and ends the span of the report, so its end is after the start of `Send` and the assertion fails. |
| R-25 | 3 | 3 | should-fix | in-change | false-test | ["path","crates/mu-server/tests/devices.rs",1029] | fixed | 0d995e59fcf9346fb6c846663708ddff1d0a2be7 | 3 |  |  | The test of the scenario `A caller with the scope read` never checks that the device with the scope `read` gets the positions of the person. It reads the device's own stream only for the record `desk`, and it checks the positions on a second reader on the Unix socket. A server that leaves the positions out for a `read` caller passes each test. |
| R-26 | 3 | 3 | should-fix | in-change | wrong-behaviour | ["path","crates/mu-server/src/service.rs",1749] | fixed | aff267946a8c05dfa97ec2033d694ad2de8557e7 | 3 |  |  | A rename can lower a position of the person that a client just reported for the new id, against I1. The store puts the renamed world into the engine, which connects it with `autoconnect`, and then deletes the old password item, which can be a call of the 1Password program. The presence moves only after that. In between, a client can see a new line and report it for the new id. `Presence::rename` then drops that row as an old one and puts the lower position of the old id there. The client does not report the number again in the same call, so a client that starts later shows `*` for lines that the person saw. |
| R-27 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A read position stops before an unseen line"] | fixed | b7548aa1026ea11220ccf2ff818f0e9dbdbf2d24 | 3 |  |  | the requirement 'A read position stops before an unseen line' is PARTIAL: Each of the four scenarios holds and has a test. The sentence breaks on one input: "The core SHALL report, for each stream of a seen line, the number of the last event before the first unseen line of that stream." With the layout of the first scenario, the lines 10 and 20 come in combat and main and stay hidden, and line 15 in main is visible. Then the position 10 of the person for main comes. The first unseen line of main is now 20, so the position is 19. The core reports 10, because Entry::cover sets the first unseen event to 11, a number that no unseen line has. Line 15 stays uncovered, so another client whose layout does not show line 20 keeps the mark for a line that the person saw. D7 of design.md states this shortcut, but neither the requirement nor Not covered does. The spec or the code must change. |
| R-28 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"WatchPresence gives the records and the positions"] | fixed | 0d995e59fcf9346fb6c846663708ddff1d0a2be7 | 3 |  |  | the requirement 'WatchPresence gives the records and the positions' is PARTIAL: The code does what the requirement states. The scenario `A caller with the scope read` says that the device gets the positions of the person, and no test reads a position on the stream of a device with the scope `read`. `a_device_with_the_scope_read_reports_nothing` reads only the record `desk` there, and reads the positions on the Unix socket. See ver-1. The other three scenarios have a full test. |
| R-29 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A revoke removes the record of the device"] | fixed | 0d995e59fcf9346fb6c846663708ddff1d0a2be7 | 3 |  |  | the requirement 'A revoke removes the record of the device' is PARTIAL: The code holds for the whole sentence and each scenario. The scenario 'A caller that leaves during the revoke' has no test that fails without its behavior: a_revoke_whose_caller_leaves aborts the caller only after the server removed the record, so it also passes with no task of its own for the revoke (ver-1). |
| R-30 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The client reads the focus of its window"] | fixed | 0d995e59fcf9346fb6c846663708ddff1d0a2be7 | 3 |  |  | the requirement 'The client reads the focus of its window' is PARTIAL: The code holds. The scenario `The mode of the terminal` has no test that fails without its behavior: `the_focus_report_goes_on_and_off` calls `report_focus` itself, and the tests of the built client send the focus bytes without a check that the client asked for them. If the call at `crates/mu-tui/src/run.rs:130` goes, each test still passes and no terminal reports its focus. Add a test like `bracketed_paste_at_the_start_and_at_exit` of `crates/mu-cli/tests/client.rs` that reads `ESC [ ? 1004 h` after the start and `ESC [ ? 1004 l` after the quit. |
| R-31 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"Only a drawn pane at its newest row counts"] | fixed | 24f17e55c9f6a1dba3c504920854df0847b5dc67 | 3 |  |  | the requirement 'Only a drawn pane at its newest row counts' is PARTIAL: Both scenarios hold and have tests. The code breaks the sentence "The client SHALL count a pane as visible for the read positions only if the last frame drew the pane". Input: the search view is open over the pane of `alpha/aria`, and the game sends a line. The pane is not on the screen, and D10 says that it is not drawn, but the client counts it as visible and reports the line as seen. See ver-1. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .changes/unreleased/Added-20261223-161013.279.yaml | b65aefae674325fb66ce0c10fed5b61e6170b6f0 | sha256:c5e80407d57576982ecb6059277c08e5e34a9d9b8be9842f2ed43c9727be2848 |
| .changes/unreleased/Added-20261223-161013.286.yaml | 060574c05c81773090005cc2e485076b1930dcba | sha256:13b97e71bb1e93612decbd92a71aa45a68db369f28516c57485fd23bad81ec0c |
| .changes/unreleased/Changed-20261223-161013.293.yaml | 794e7ba5fdaad7454c81accebb5fa6da53a945ed | sha256:2f6b2c5ec71821f9996843a6666967afcbeb8831173e714d9c629423e7d7c180 |
| architecture/model.c4 | 8d513c0dcce3d4827d42144c5fec5004ad3db3c6 | sha256:16874253a68fe8544d9932b8a8b3fb440d2192394e36569eeb590fe7d70a4951 |
| architecture/target-views.c4 | f4b6f830e0cfcc61471389d392ff1590222ff933 | sha256:37a6e20850c49d7f7de13502bd2b28d616b1724293431e760af4bee064ec452f |
| architecture/target.c4 | 14d924c426d28e7bad4df04fce25d9ecf4349cfd | sha256:4aaca0d17150f4b2d88d3d8b6f9c278d4c3f091562ea7d552ec4815e00cb1537 |
| crates/mu-cli/src/config_verb.rs | 0d791c301cc9d3ba7bf5ef2b2d9d4c3cc019420c | sha256:30d1277545e9850afb70755c574a069bd1347a9b5105e196ad02311bf80ff52e |
| crates/mu-cli/src/device_verb.rs | 816613d7da1e7426f11e166a1acd5e96cc244041 | sha256:a08099e6e253f3849c24ff480f7fd866df8db9f3db2c9d2089b6a261a1e1194b |
| crates/mu-cli/src/lib.rs | e93dc374ec9a976c3d49a6407b80708baa5aa71e | sha256:9134e93a1aa628056c7726477934ffc18d5de6bbdbb32698f309d9d40ff6e098 |
| crates/mu-cli/src/pair_verb.rs | 445c7d9496219f7fa0c6a5489c42fdb4c34d6b30 | sha256:8a4a7c23b3718ab19a5bc7248a4eee31535b0f0bda84baac624793d1c47930e9 |
| crates/mu-cli/src/question.rs | ded2639b95dd285fa33d7dc0b6633706c3a0f450 | sha256:1b28d09d85c8ad31d607239377e0bb7facedf7a383c5772af9ca5472a78b05a4 |
| crates/mu-cli/src/server.rs | 9c88c7f99ddbba4c7f346f93f100c1c00ed6e5f6 | sha256:75696aab877258f30dba3bdfb075f13ad686dfc26e84047c981bfbe7887545fc |
| crates/mu-cli/tests/config_store.rs | a169946afb965a874b0956c1c937d8c699d8cb45 | sha256:f63cc0a63293c0befc99f9fbceeccfc41d61362fbb83c1dc7a6fe2e858738fff |
| crates/mu-cli/tests/pairing.rs | 808bc49ec8c41ff27d859e1f9e9764d7610ef299 | sha256:bf6ed8be1e8b92b2a4bff0fbf7207c2598d3c21b04749c9c466751d2413ce401 |
| crates/mu-cli/tests/presence.rs | 3379504e24c493da74d2830bfb20a27cd59ee282 | sha256:c243f059fe8bfac3c864e6604c48ec3825b34209d5e9390acde7c6e21437fdc5 |
| crates/mu-cli/tests/remote.rs | b7a97586e91020d7a1bcecd699280650fbef1ea1 | sha256:474e26aa7130b6c59eb3080c484f3053a0d59fd1af84e1fa6bdf8a886989eac1 |
| crates/mu-cli/tests/server_control.rs | 0aee3e792387a6fe834587fc7ee995f0e846e7c5 | sha256:2c8af2c755fb7bd0182f641ff46a742f3e40c14edfb3e3cbc7c81641c6f41598 |
| crates/mu-cli/tests/source_rules.rs | 9919ef5ab3be92a5e7cdfdd35066ac3df56965a2 | sha256:5f7236d710393e5761522e4f6ea10cff9889ce7eed5b53c8b50e25bb1e608f7f |
| crates/mu-cli/tests/support/mod.rs | be4dfcb426111915c11ca6398155bdc0bb6e482a | sha256:225282cec2cc317d3684649f3d2132e94cd00bce35ab3bfe676060de388ec3c8 |
| crates/mu-cli/tests/support/presence.rs | a4dd4420c52cf1b04ff1b700fab2adc7c83e60ed | sha256:3d08cec6b4847fa92c49d8efd9e849532ef8da7ea2954196b80f4b814d62fc3f |
| crates/mu-cli/tests/telemetry.rs | f47d5606d40b941053c7b73c3e781c760144f5d0 | sha256:e695124367e15eaec67cc9c5b3cab1e64ca655e42017c17ff8970175ab088996 |
| crates/mu-client/Cargo.toml | 91449a40257983ff9dd29c29cc0dd3ffe42e5d2c | sha256:e4eaa5f8f5c3deeef268788181f67709739c306d18b75685293fce2c9c5601a8 |
| crates/mu-client/src/client.rs | 68ebd35cd8befca5f7a6bf26042e61e4b4408daf | sha256:2981afde731531b2e4f8bdb779f64d831564fabbd2380c5b41295b6d8cbc02b0 |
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
| crates/mu-model/src/core.rs | e72d3a0a75e418634d23246888bd88554cf9da9e | sha256:913501d39a40c0257ff68a8eac13beb798814554963c7b874f8a7998cac53b33 |
| crates/mu-model/src/drive.rs | 728e42bcd9949e386d012fe92ebe48ef7e58d6af | sha256:ae573a243751897d6ccae60e8555ddac363fb591b2f0f8abe08b6b01850f614d |
| crates/mu-model/src/input.rs | fb6202872e23396fd2fac9d44ee851b845f3a8c0 | sha256:939e174f5f27ca141af0cae3067a85f7128e965d9e1cdcaaa2ed0b9e02a44e33 |
| crates/mu-model/src/server.rs | 61eef518aabaaa1179efb5a0e0eb1ea96ee150cc | sha256:542d3ce86c36736de36a5633c9b733c8c57da011f191e48d1f9bf42c97b2d03b |
| crates/mu-model/src/state.rs | 908c64fe6225b83b547c556b6cd177bcd444a35a | sha256:0a02e7b450ff578213cec1b6d36765fb6cd251679eb31755b2596abacbf37096 |
| crates/mu-model/src/state/lines.rs | 80fda2078481f6c15c06ef1d5a82d00eb5ccbf43 | sha256:220eea860d9fcacf012101352b29794e48965f9b5867d7299ceeb2c9b206726a |
| crates/mu-model/src/state/session.rs | 00b8adad228af60b524169e5f2d5dd73378ecc3d | sha256:e1b4774c143b17615355cbc705e2874143bb80b5e2b708b8d19a24de1bee23b7 |
| crates/mu-model/src/state/sight.rs | 2d6a8627816e13c0d5af5b13884b5ebe295716e7 | sha256:38a729699587185353195a074d31779802c4d9ab8f2cc82c222ee1e437c6f8f7 |
| crates/mu-model/src/texts.rs | 5d31c031bbdad9ce1ca586f72b428a7b0d6f081b | sha256:c862265184a44324da78f6f82b74053c646514215ea1eec42bb865fdfeb5173e |
| crates/mu-model/tests/drive.rs | e0b74ab0813da815169808d011c0d9f5af7143f7 | sha256:08adb25eb18de237cdcaa8ddf7603de36d1ccce4b669e199072b6f9b3e3b0a10 |
| crates/mu-model/tests/presence.rs | adca2189cb03674aa80328037881f5f8360618e0 | sha256:17e543180d9c6ee90c2a4000b34778dd08427fb7a7e3ea0a59db5feb497cf25d |
| crates/mu-model/tests/unseen.rs | c6271ae035ecc7186b8057e217a9f11b6acd0cf9 | sha256:9b6cb9588013b7ffa17b63207de2d4277d358de8148153c3a01417de752519b6 |
| crates/mu-proto/proto/mu/v1/portal.proto | 72e381a1e67ff6ef49c772470e245cb63f6c72c6 | sha256:8f2c1c7703c934dbe35197ecd86a84587df8324137a3bb0b2f4a23da1ab11a0d |
| crates/mu-server/src/access.rs | 6edc0e243f473e85796873e77476dbba4f2007fd | sha256:d078f297cb05dfe56897e2db56b2b5be77b5efb4216698aebbd2be90c5891dc9 |
| crates/mu-server/src/access/tests.rs | dbf4fc8a399c2e48a2ed3d54b6f309082f9a3351 | sha256:40abcdf71765f9931becbad7289c141bee0205603a380e19972aab47b951fa85 |
| crates/mu-server/src/devices.rs | a458d8434d856c8ca70e40512c7f73ea28eb7a05 | sha256:620acec8dd086cc281cee9565f45a8be236bc3dda8b8c0242fc2d55fbd2c7ecb |
| crates/mu-server/src/devices/api.rs | 3a8ab83165675a4626e02317b0dc343fb763444c | sha256:62a120429a77261d597aecf40aa9980437cf200e568832885bd43b16987cc201 |
| crates/mu-server/src/devices/listener.rs | 2333f705e3c74cc4098bfd52fdba3e2ff2dba8d0 | sha256:0db69e383a1f322900e600ceaaabba765befa101c67cb865cd83948d387c81da |
| crates/mu-server/src/devices/registry.rs | baa2b79a106f1646a2983256b7fbdbf4298eed62 | sha256:be37b71cd650afe5ed6e6790614c8a5fb6b89a9a936a07894a83b0bfb58c0ca5 |
| crates/mu-server/src/host.rs | 2a6768ce3a7b01592441d80f5248cf4026828f28 | sha256:1230fb92e593d27e1020963c421c9a3ff6c74c08f946a29622cc3d2f348a86ec |
| crates/mu-server/src/lib.rs | 489b385e3ed976120ad7adac4bc2d43e48c613b7 | sha256:f1b4d627de055d1e4b842bdff063cc9d2eb7dc6345b10f0b1499f5f76218849b |
| crates/mu-server/src/presence.rs | b334986066b3725594070edd190b3cb623ddaa17 | sha256:dbc2d7b1a63598f7a84df9572378c7f8458b8fac8da1001f9824a7528a42b430 |
| crates/mu-server/src/presence/api.rs | f70e5a120db49786244d2e798e7d0ea0b6870c1a | sha256:55aa95575395bb6a6992014d38a2214ef3d51682a4d35eb1c8f8db2ccfece7a7 |
| crates/mu-server/src/presence/store.rs | 3b52a9c5984c247bf36748ccf71344b9d79bdf5c | sha256:eebc869e92b72550fc8162a49df23ec0bc15a458591169d6e5acdc85e22e67fb |
| crates/mu-server/src/presence/tests.rs | 6d0e7f562770169cea6c9ca88f6fab3f0ca3097a | sha256:35be1f26b2790bc64fc9a2d4e801810aef2e776f6a283b47f4e221c83bcc5e39 |
| crates/mu-server/src/serve.rs | b222d982c590c459df4f5a6eb830c3a053ae1552 | sha256:3868d5cfe1c37d813f584bf7ad9dcf0995197c08a92a9ba51f4ee06277d439ba |
| crates/mu-server/src/service.rs | d8c12a3e0312ab701816b5b514d677aa7fc2c742 | sha256:2b08ea3e4d95cccb6a7b20a81e1eada659eaadf4e531b5b2eeabd267b198d1c5 |
| crates/mu-server/src/store.rs | 3450c59958514c902a2c29483fbc44409ac92db7 | sha256:042eb6dee5dabc76de18152bf3f5e8d231e2c2c547dd737082bef3fbe211658d |
| crates/mu-server/tests/data/presence-format-1.db | b7ec50bbb0153778beca29bad7c08112b0fb158e |  |
| crates/mu-server/tests/devices.rs | 520c4abd833ad1b36384ff98f5cd57cab6bf93e4 | sha256:e2d1a3d897b8ae2b3a8d207c4883f2e2d7a00ecb27a7c7eb3cc5cbe71ac5ed15 |
| crates/mu-server/tests/host.rs | 9b3d3a0c5a23bcd3ef5433d9db1a22000fd26e86 | sha256:99f4b766120efc86d5603b81129ad2e81be63e462269c639789698780c8f0814 |
| crates/mu-server/tests/presence.rs | be2e7a859b13b862a90c92ff8eafee69b7bddafc | sha256:1838eefd5bc7f8a4fb6840614281292ad8e17883dd08445327d0b7c535eb982f |
| crates/mu-server/tests/support/mod.rs | f1710f8fcfa9baf31bc989f20a686cf5676396e1 | sha256:cb3c5bacfa936a81aecd5351918fdead9cdce30bd6ae7bf557bd1ce4384908ed |
| crates/mu-tui/src/model.rs | 94a8a66e286ac2ff742502bd177083366c5f5aa4 | sha256:1ddadb34975a0f741ff8ed01aa5add4a127ea5fa4a7111fdd4d8218821eff52b |
| crates/mu-tui/src/run.rs | 56aad37ba1dabe033682d5d85f4517992d478b14 | sha256:02be34848c7ef2deb1690b98da4fb9126720c996666e22d791f86164e25f67c9 |
| crates/mu-tui/src/screen.rs | 664d7747894eb914add28fac39c322475446b0d5 | sha256:9e4ddbf5ec607b232adb0f96e10fe4e70133b2cbc64b0e87413c8879c9c8298b |
| crates/mu-tui/src/update.rs | 983369141eb6947f66af58001da30ba0166937ec | sha256:d1dca78eec6c57a576fb0a9fc421a51698944c1c9409af2efa4a07c34f5e7d8f |
| crates/mu-tui/src/view.rs | 33d3f97179dbbf45145b2f3f08ed72014c7ba17e | sha256:4c886b8d8f05b1111d12b8286a089dc5dc89214a7c7f7d6f2c9aa15956d0aa25 |
| crates/mu-tui/tests/app.rs | 7a2442117741f11c12e60d2e76ffb9be6585fb8d | sha256:fbc44efc59e59ca59f400a8dc88f847231c6f2c600cd34ae121062fd4f9114aa |
| crates/mu-tui/tests/probe.rs | 794cdce2a8cf2759aeb1b69c991eadf131a22480 | sha256:c4d805c0f51281d6e8764ece7db62b4283abc711bcfbb88b51d1e880320febee |
| crates/mu-tui/tests/screen.rs | dcfdb136c9b71cd43e7133529ebd2f2b4922909d | sha256:ca8e33c7fc6028b37aeacd846ad35071fc12a7744feb27365eb7334feeddb769 |
| crates/mu-tui/tests/support/client.rs | 6f35f339ba2615c0b47707f13a2de5a4e9140eae | sha256:1d71e717b3b00286ec6ca87cf4f9725e8449f8079b4b875e55136edcab3209d8 |
| crates/mu-tui/tests/update.rs | 1cf956f983c444afe0f6dbb485109ebac05c99bc | sha256:b6a035d6c3ea6440a25111a6508c0010e73f2e1935c1e95198c9a58677a64e91 |
| docs/src/assets/diagrams/target-state.dark.svg | 99d6ee22482c985a3d5a66900b8966035f9d45e9 | sha256:303d3db17b5bbec3ece0057dbd6e7324a374ac70df12cf3ea413bb8b81916d62 |
| docs/src/assets/diagrams/target-state.json | 2d201b047d3679f7a2bb5b5371460f201c90946c | sha256:5276de8baec51610b705dcec9808d321ee59d45b16ca6a7ef919310c21c5dd06 |
| docs/src/assets/diagrams/target-state.light.svg | d814fe228b8eb186cb268503f9edfaac37af6e08 | sha256:303d3db17b5bbec3ece0057dbd6e7324a374ac70df12cf3ea413bb8b81916d62 |
| docs/src/content/docs/architecture/server-and-clients.mdx | f6f50e04b354af12c74ab2475e314568b0953ebd | sha256:7f510c1667dfaee14ef38a0c7a1e8ab04aeef315b5a4d576bd04da129dfb5dd8 |
| docs/src/content/docs/architecture/target.mdx | 14a25d8af5ef35f4c785fe1079cf80a3c9774e99 | sha256:06575e5fad7c10822ac7c4af7bd1200065faea1006d0ae4a1a5c1e0f9c609677 |
| docs/src/content/docs/contributing/stored-data.md | eae35feb8f8232466879c172e710f67633c86a86 | sha256:bc5983782fdc6673b1a342d66454ec69f7fff02fe878a6fb98e6c1f5f0b6a382 |
| docs/src/content/docs/decisions/api-access.md | db1db9d975768707d201aba90ff33973a6660297 | sha256:219a93413e6a1e03a93a25f39bfc494bcd6068c3ea865dbb1d3df7cd4183490a |
| docs/src/content/docs/decisions/command-names.md | ec995302c95fc9b2b6a15f3adcc9a2f1fecfadd2 | sha256:fb4fe91469457662f2fd4477a5b97ea592c19b17b5dd450df377b03895240563 |
| docs/src/content/docs/decisions/presence.md | 921e71b4e61659f797000e94ccbb08f20455035a | sha256:78cb7db02622e4b2a093f1fd246efde1a4482ae37103cf9a1c43a3d1c36110c3 |
| docs/src/content/docs/decisions/telemetry.md | b97c7f0ae283c7b0581b6eb4c1313639f0a24870 | sha256:be2f38fed592f1b5e9bf5ab9c48015cd1c47f6335c172dc87fdd4a51af952354 |
| docs/src/content/docs/glossary.md | d4c74a5004b44386b82a5c438979405b05a759de | sha256:3a367987cd32844a63daec9d4ead8ad02d0aa2281ecb0991a11214e4832dd6e0 |
| docs/src/content/docs/guides/client.md | 8c1ecf8f40a683926629ecd45c70995bd938a63d | sha256:bf3de110e787e1511ca9b46f2c047ea3d7e86c80145d9ac7555e1ba3566246cc |
| docs/src/content/docs/guides/devices.md | 26ad205db950cc2f8d5dc05b8fd997911d939ff8 | sha256:eba03627b563aff16f1c3a8fcaa812f9a18eadda68107fb494f02343185af4f4 |
| docs/src/content/docs/guides/first-run.md | cb879b7f63a9d9736aff2b5ce2af4029c4d7b236 | sha256:78358db735ec268854960d01a8a071550e32956c31e7f7817201396939d66d01 |
| docs/src/content/docs/guides/layouts.md | 187c996754e1e5a6422562669b1fc386836e2a3c | sha256:889090f7cf42dcc8a38b9b5079a3e526e3b014f01181eb46e0c6aab96d04f2e7 |
| openspec/changes/presence/.openspec.yaml | 6f382064d13e4b12aea97e07661231b76c8c8a56 |  |
| openspec/changes/presence/clarify.md | d405b8558ce1d6d294f8c8a756f7f1c4f6d0080b |  |
| openspec/changes/presence/design.md | 99382162ec8f5a6ae2792bac137908175bc65145 |  |
| openspec/changes/presence/explore.md | b14b2417980800a930a63a4e506d08ebf68ccf44 |  |
| openspec/changes/presence/proposal.md | 380d5cae98b975c8dc42e46922a6a6356d4a7f60 |  |
| openspec/changes/presence/specs/api-access/spec.md | 744a693ac2ee3e61197d7920afefc99a0cab6238 |  |
| openspec/changes/presence/specs/client-config/spec.md | 483be3fe6fd2190ed035870b99e2aa5c9c6e681d |  |
| openspec/changes/presence/specs/client-model/spec.md | 3e54e2a4c586a42fa105e8e61d08ebe854085015 |  |
| openspec/changes/presence/specs/config-store/spec.md | efe0ffef36212c416d37efe9b183c57010a44375 |  |
| openspec/changes/presence/specs/device-pairing/spec.md | 79f8f55fdb28279a6668785263a53d637fc6baf0 |  |
| openspec/changes/presence/specs/device-presence/spec.md | d073d4bace3b1996a9c8a721bfee4305bdd3fae9 |  |
| openspec/changes/presence/specs/telemetry/spec.md | 94a517f572c60a686abf60cec061cb0a336c7f1f |  |
| openspec/changes/presence/specs/terminal-client/spec.md | 96f8063d68df068b56271d9a422af5dc22f8a532 |  |
| openspec/changes/presence/tasks.md | sha256:d41e0a94dd8b2706ccfd18ecce08d98a4500f5080697a63cf0cce2831810a0fa |  |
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
