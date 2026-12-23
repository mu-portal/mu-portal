---
verdict: changes-requested
phase: plan
reviewed_at: 2026-12-23T19:51:30+00:00
head: 43e4a4cc656add4f44783a79a96a9790ee70878f
round: 1
next_id: 16
lenses:
  spec-lint: ok
  plan-approach: ok
  plan-fit: ok
  plan-edges: ok
  verify: not-applicable
  second-opinion: not-applicable
---
# Review

## Questions

- osr-plan-edges: Which exit status and output does `mu device forget 'test-*' desk --yes` give when `test-1` goes and `desk` is attached or matches nothing? The specs give 0 when matches go and 1 for one name that stays, and nothing for a mix.

## Intent

| item | source | requirements |
|---|---|---|
| The change gives the server one presence record for each device | goal | The record holds the last use and the current world; The connection identifies a paired device; WatchPresence gives the records and the positions; The presence survives a restart; A revoke removes the record of the device |
| attached or not | goal | A device is attached while a client reports |
| the time of the last activity | goal | The record holds the last use and the current world; The clock of the server gives the time of the last use |
| the world in focus | goal | The record holds the last use and the current world; The core reports its presence |
| a read cursor for each world and stream | goal | A read position only goes forward; The server ignores a position that it cannot use; A world has the positions of at most 256 streams; The positions belong to one journal; A renamed world keeps its positions; The core reports its presence |
| The server keeps a presence record for each device. It holds whether a client of the device is attached, the time of its last use, its current world, and a read position for each world and stream. | what-changes | A device is attached while a client reports; The record holds the last use and the current world; The clock of the server gives the time of the last use; The connection identifies a paired device; A read position only goes forward; The server ignores a position that it cannot use; A world has the positions of at most 256 streams; A revoke removes the record of the device; An attached client gets a new configuration; The telemetry holds no presence |
| The server also keeps the read position of the person for each world and stream. It is the highest position that any device reported, and it never goes back. The mark `*` uses it. | what-changes | A read position only goes forward; The positions belong to one journal; A renamed world keeps its positions; The position of the person clears the mark; A visit clears the mark on one client; Another journal clears the positions; A shown line gives the unseen mark; A lost connection gives the unseen mark; The tab of a world marks unseen news |
| `ViewService` gets the call `WatchPresence`, a stream of the records and of the positions of the person. It needs the scope `read`. | what-changes | WatchPresence gives the records and the positions; The calls that need the scope read |
| `PlayService` gets the call `ReportPresence`, one open call for each client, with a stream of reports. It needs the scope `play`. A device is attached while such a call is open. | what-changes | A device is attached while a client reports; The calls that need the scope play; The core reports its presence; The core goes on with no presence; Metrics of the presence; The span of a report ends early; The telemetry holds no presence |
| `DeviceService` gets the call `ForgetDevices`, and `ListDevices` also gives the presence. Both work only on the host. | what-changes | The calls that only the host can make; A line of mu device list shows the presence; mu device forget removes records of the host |
| A line counts as seen when a pane that shows its newest row holds it, the terminal window has the focus, and the client was used in the last 10 minutes. The table `[seen]` of the client configuration changes both rules. | what-changes | When a line counts as seen; The lines that a pane shows; A read position stops before an unseen line; A lost connection that no output shows; The client reads the focus of its window; Only a drawn pane at its newest row counts; The table seen sets when a line counts as seen; The fields of a client layer |
| The records are in a file of their own beside the journal, `<journal>.presence`. | what-changes | The presence survives a restart; A presence file that the server cannot use; The positions belong to one journal |
| **BREAKING**: `mu device list` also shows the clients on the host. It prints `attached`, the time of the last use or `not attached` in the place of `connected` and `not connected`. It also shows the current world. With nothing to list, it prints `no devices`. | what-changes | A line of mu device list shows the presence; mu device list shows the paired devices |
| A new verb, `mu device forget`, removes the records of old clients on the host. | what-changes | mu device forget removes records of the host; mu device forget asks first; mu device forget names what it cannot remove |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-1 | plan-approach | blocker | in-change | A position of the person clears only the entries that exist when it comes. The watch and the event stream open at the same time, so the first positions can come before the journal is loaded. No decision applies them to a line that loads later, and the server sends an unchanged position only one time. | specs/terminal-client/spec.md > Scenario: A client that starts again — "the top row shows `beta/bryn` with no `*` after the load" | State in D7 that the core keeps the positions of the person with their journal id, also before the Reset of that journal, and that an event at or below the kept position of one of its streams is seen when it comes. Add a test where the positions come before the lines. |  |  | unmet-requirement |
| R-2 | plan-approach | blocker | in-change | The requirement map gives D6 and D9 for the drop of the positions in the core, but D6 states only the drop in the server and D9 names no journal. With D7 as written, the core still holds 100 after a new journal, so it never reports the position 5. | specs/client-model/spec.md > Scenario: A restored journal — "the next report holds the new id and the position 5" | Add to D7 what a Reset of the event stream does: the core drops its entries, its visits and its reported positions, and takes the new journal id for the next report. Name D7 in the row of the requirement map. |  |  | unmet-requirement |
| R-3 | plan-approach | should-fix | in-change | D6 and the scenario rename a world to the id of a removed world with a read position. The server refuses that rename while the journal holds an event of the removed world, so with a journal file and a real read position the rename does not happen and the THEN does not hold. | specs/device-presence/spec.md > Scenario: A new id with old positions — "the position 50 for a world `alpha/ann` that was removed" | Add to the GIVEN that the journal holds no event of alpha/ann, and say in D6 when that occurs, such as a journal in memory that dropped the old events. Or remove the scenario and the rule. |  |  | unmet-requirement |
| R-4 | plan-edges | should-fix | in-change | I6 breaks when the caller of a revoke goes away. The key is gone at the first poll, the record goes only after the connections ended, and a dropped handler never reaches that step. A second revoke finds no device, so the record stays until a restart. | design.md > D3: The key of a record — "`revoke_device` removes the record after `Registry::revoke` ended the connections, so no report comes after it." | In D3, run the wait and the removal of the record on a task that outlives the call. In task 1.4, add the test a_revoke_whose_caller_leaves to crates/mu-server/tests/devices.rs: drop the RevokeDevice call while a report connection is still ending, and assert that no record of the device exists. |  |  | unmet-requirement |
| R-5 | plan-edges | should-fix | in-change | The scenario of the keys ends at 9 seconds with no report. A core that never sends a new time of the last use passes it, and no scenario or named test shows the silence while nothing changes, although the age grows all the time. | specs/client-model/spec.md > Requirement: The core reports its presence — "IF only the time of the last use changed, THEN it SHALL wait 10 seconds from the report before. It SHALL send nothing wh" | In task 3.4, let only_keys_wait_ten_seconds run on the paused clock past 10 seconds: no report before 10 seconds, one report at 10 seconds with the age of the last key, and no further report in the next minutes with no key. |  |  | unmet-requirement |
| R-6 | plan-edges | should-fix | in-change | The presence watch and the event stream are independent, so the whole first message can reach the core before the Reset that gives the journal id. The core then ignores its positions, later messages hold only changes, and the marks stay. The planned test feeds only the good order. | specs/client-model/spec.md > Requirement: Another journal clears the positions — "SHALL ignore each position of the person that belongs to another journal than its lines." | In D7 or D9, state that the core keeps the last positions with their journal id and applies them when a Reset gives that id. In task 3.3, add a test to crates/mu-model/tests/unseen.rs that gives the positions before the Reset, and one that gives those of a new journal before its Reset. |  |  | unmet-requirement |
| R-7 | plan-edges | should-fix | in-change | The drop at the start is tested only with 100 against 60. No test has a position equal to the last event or one past it. The design also does not put the check before Portal::start, whose sessions can append events first, so a stale position 61 could survive and hide a new line 61. | specs/device-presence/spec.md > Requirement: The positions belong to one journal — "**WHEN** the server starts with a copy of the same journal whose last event has the number 60" | In D6, say that the server reads Journal::last and drops the positions before Portal::start. In task 2.2, extend an_old_copy_of_the_journal: with the last event 60, a position 60 stays and a position 61 goes. |  | severity? blocker 0.64 | wrong-behaviour |
| R-8 | plan-edges | should-fix | in-change | The spec moves the current world of a record at a rename. D6 moves only the rows of the positions, D1 also keeps a current world for each open client, and no scenario or named test reads the current world after a rename. | specs/device-presence/spec.md > Requirement: A renamed world keeps its positions — "A record whose current world has the old id SHALL get the new id." | In D6, name the current world of each record and of each open client. In task 1.2, add the unit test a_rename_moves_the_current_world to crates/mu-server/src/presence.rs, with one attached client and one that left, and read the record again after the attached client leaves. |  |  | unmet-requirement |
| R-9 | plan-edges | should-fix | in-change | No scenario and no named test reports an unknown current world. The scenario of the removed world reports only positions, so a server that stores the unknown id passes each planned test. | specs/device-presence/spec.md > Requirement: The server ignores a position that it cannot use — "IF the current world of a report is unknown, THEN the record SHALL hold no current world." | In task 1.2, add the unit test an_unknown_current_world to crates/mu-server/src/presence.rs: report beta/bryn as the current world with a good position of alpha/aria, and assert no current world, the position, and an attached record. Add the same case with no current world in the report. |  |  | unmet-requirement |
| R-10 | plan-edges | should-fix | in-change | The age comes from the client, and the server subtracts it from its clock. No rule or test covers an age larger than the clock, an age of 0, or a client clock that went back, so the subtraction can overflow or give a time in the future. | specs/device-presence/spec.md > Requirement: The clock of the server gives the time of the last use — "The server SHALL subtract the age from its own clock." | In D2, state that used_ago_ms is unsigned, that the client sends 0 for a negative age, and that the server saturates. In task 1.2, add the unit test the_ages_at_the_edges with 0, the age equal to the clock, and the maximum of the type. |  |  | wrong-behaviour |
| R-11 | plan-edges | should-fix | in-change | Two rules of the span have no scenario and no named test: the status error after a bad first report, and no span for a later report. The one scenario of the requirement sends one good report. The span ends early, so the usual path of `traced` does not give the status by itself. | specs/telemetry/spec.md > Requirement: The span of a report ends early — "IF the first report is bad, THEN the span SHALL have the status `error`. A later report SHALL make no span." | In task 6.1, add the test a_bad_first_report_fails_its_span to crates/mu-cli/tests/telemetry.rs, with the device name My Laptop, and assert the status error and no byte of that name. In the_span_of_a_report_ends_early, send a second report and assert exactly one span ReportPresence. |  |  | unmet-requirement |
| R-12 | plan-edges | should-fix | in-change | The position 4711 is past the last event of a small test journal, so the server drops it. The test then never sends a kept position through the raise, the write of the file and the watch, and a log line there would pass. | specs/telemetry/spec.md > Requirement: The telemetry holds no presence — "reports the current world `alpha/aria` and the position 4711, and the server stops" | In task 6.1, start the test server on a journal with at least 4711 events, and assert through WatchPresence that the position of the person is 4711 before the stop. Also report one position past the last event, so that the path of the drop is tested too. |  |  | false-test |
| R-13 | plan-edges | should-fix | in-change | The write within one second has no named test on a running server. The restart scenario stops the server, and the stop writes too, so a server that writes only at its stop passes it. | specs/device-presence/spec.md > Requirement: The presence survives a restart — "It SHALL write a change within one second, and at its stop." | In task 2.2, add the test the_presence_after_a_kill to crates/mu-server/tests/presence.rs: report, wait until a second connection to the file reads the position while the server runs, and do so with no stop of the server. |  |  | unmet-requirement |
| R-14 | plan-fit | should-fix | deviates-design | D5 gives the presence file the application_id `mupr`, which the pairing file of mu-remote already has. Each kind of private file has its own id, so the server cannot tell a pairing file from a presence file. | design.md > D5: The file — "with a `Kind` of its own: the `application_id` is the bytes `mupr`"; scope basis: design.md > D5: The file — "with a `Kind` of its own: the `application_id` is the bytes `mupr`" | Name an unused id in D5, such as the bytes `mups`, before task 2.1 commits presence-format-1.db. In use today: `mujl`, `muim`, `mudv`, `mupr`. |  | scope? in-change 0.83 | unmet-requirement |
| R-15 | plan-fit | should-fix | in-change | `<journal>.presence` is built the same way `device_file` builds `<journal>.devices`, and the design names no helper to reuse, so the plan leads to a second builder of a file beside the journal. | design.md > D5: The file — "The file is `<journal>.presence`, beside `<journal>.devices`." | Say in D5 and ## Reuse that `device_file` of crates/mu-cli/src/server.rs becomes one `beside(journal, suffix)` that builds both `.devices` and `.presence`. |  | severity? suggestion 0.63 | drift |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 43e4a4cc656add4f44783a79a96a9790ee70878f | f84445230d135d820fc6d304176e41a7ba093ae3bc4f2f3edaf4fc7019465b1a | b240769d02e3 | changes-requested | 15 | 0 | 0 | 0 |  |

## Judge

judge: 30 questions, 0.001 USD

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.

## Verification runs

None.

## Dropped

None.

## Lens notes

- plan-approach: The three telemetry requirements have no item of their own in What Changes. The section Modified Capabilities of proposal.md names them. The intent map puts them under the items of the calls and the records that they measure or protect.
- plan-approach: Checked in connectrpc 0.10.0: a call with a stream of requests passes the body to the handler with no buffer and no limit of the whole body, so the open report call of D4 can work.
- plan-approach: Checked in the pinned revision of termina: FocusTracking, FocusIn and FocusOut exist, as D10 states.
- plan-approach: The design names no rollback step, and it states that a downgrade is not supported. The presence file is new and an older build does not read it, so this is no finding.
- plan-edges: I1: A position of the person never goes back within one journal \| enforced at crates/mu-server/src/presence.rs \| boundary test a_position_only_goes_forward, a_lower_report_of_one_device
- plan-edges: I2: A caller with the scope read changes no record and no position \| enforced at crates/mu-server/src/access/policy.cedar \| boundary test a_device_with_the_scope_read_reports_nothing
- plan-edges: I3: A paired device writes only its own record \| enforced at crates/mu-server/src/presence/api.rs \| boundary test a_paired_device_cannot_name_another_one
- plan-edges: I4: A position never passes a shown unseen line of the reporting client \| enforced at crates/mu-model/src/state/sight.rs \| boundary test a_position_stops_before_an_unseen_line
- plan-edges: I5: A typed event changes no position \| enforced at crates/mu-model/src/server.rs \| boundary test a_typed_text_moves_no_position
- plan-edges: I6: After a revoke no record of the device exists \| enforced at crates/mu-server/src/devices/api.rs, and not when the caller leaves (ped-1) \| boundary test a_revoke_removes_the_record
- plan-edges: I7: The server never replaces a presence file that it cannot open \| enforced at crates/mu-identity/src/private_file.rs \| boundary test a_damaged_presence_file_keeps_its_bytes, a_presence_file_of_a_later_format, a_presence_file_that_others_can_read
- plan-edges: I8: No position is past the last event \| enforced at crates/mu-server/src/presence.rs \| boundary test a_position_past_the_last_event (51 of 50) for a report; none at the edge for the start (ped-3)
- plan-edges: I9: forget removes no attached client and no paired device \| enforced at crates/mu-server/src/presence.rs \| boundary test a_client_attaches_during_the_question, forget_names_a_paired_device
- plan-edges: I10: The export and the log hold no position and no host device name \| enforced at crates/mu-server/src/presence/api.rs \| boundary test a_report_leaves_no_trace_in_the_export, with a dropped position (ped-8)
- plan-edges: I11: A world has the positions of at most 256 streams \| enforced at crates/mu-server/src/presence.rs \| boundary test the_257th_stream, for the person; none for the limit of one device
- plan-edges: I12: idle-minutes is always from 0 to 1440 \| enforced at crates/mu-config/src/layer.rs \| boundary test a_number_of_seen_that_is_too_high (1441); none that 1440 and 0 are accepted or that -1 is refused
- plan-edges: Past the limit of 10 findings, all on edges with no test: idle-minutes 1440, 0 and -1 in task 3.1; the idle time at exactly 10 minutes in task 3.2, which has 9 and 11; the character ? and a refused character of DevicePattern in task 5.2; a stdin that ends during the question of mu device forget in task 5.2; a presence file of another kind in task 2.2; a position 0 when the first event of a stream is unseen in task 3.2.
- plan-edges: Past the limit of 10 findings: no test shows that an open reader of WatchPresence learns that a record went after a revoke or a forget. D2 puts each record into each message, but the requirement says each record that changed, and a removed record is in neither list.
- plan-edges: Past the limit of 10 findings, a property candidate: I1 and I4 have an unbounded domain. proptest is a dependency of mu-server and mu-model, and crates/mu-model/tests/changes.rs is an example. The property for I4 is that no order of lines, looks and visits gives a position at or past an unseen shown line.
- plan-edges: No enforcement script of the change exists yet, so no probe ran. The code of private_file.rs was read, and its checks of the mode, the kind and the later format carry I7.
- plan-edges: Each scenario of the delta specs has a named test in the task that covers its requirement, so there is no uncovered-scenario finding. No modified requirement drops a check of today other than the sentence about the state of a client, which no test holds.
- plan-fit: pfi-2: the same suffix block also stands in other places (journal/file.rs, listener.rs, migrate_verb.rs), so it could be read as a third-copy, which allows only blocker or note. It is graded change-vs-repo against device_file, because no requirement, ask or goal makes it a blocker.
- plan-fit: The other rows of ## Reuse name the closest pattern: private_file and the device store, watch_stream, watch and Reopen of events.rs, route and the tabs, wildmatch, and the question of pair_verb.rs.
- plan-fit: The idle time of 10 minutes is already configurable in the plan: [seen] idle-minutes, specs/client-config and D11, through the existing client layers.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/terminal-client/spec.md","Scenario: A client that starts again"],"the top row shows `beta/bryn` with no `*` after the load"] | fixed | 8ace6ff77a99f602b310e80fc7fe505e20f4804c | 1 |  |  | A position of the person clears only the entries that exist when it comes. The watch and the event stream open at the same time, so the first positions can come before the journal is loaded. No decision applies them to a line that loads later, and the server sends an unchanged position only one time. |
| R-2 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-model/spec.md","Scenario: A restored journal"],"the next report holds the new id and the position 5"] | fixed | 8ace6ff77a99f602b310e80fc7fe505e20f4804c | 1 |  |  | The requirement map gives D6 and D9 for the drop of the positions in the core, but D6 states only the drop in the server and D9 names no journal. With D7 as written, the core still holds 100 after a new journal, so it never reports the position 5. |
| R-3 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/device-presence/spec.md","Scenario: A new id with old positions"],"the position 50 for a world `alpha/ann` that was removed"] | fixed | 8ace6ff77a99f602b310e80fc7fe505e20f4804c | 1 |  |  | D6 and the scenario rename a world to the id of a removed world with a read position. The server refuses that rename while the journal holds an event of the removed world, so with a journal file and a real read position the rename does not happen and the THEN does not hold. |
| R-4 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D3: The key of a record"],"`revoke_device` removes the record after `Registry::revoke` ended the connections, so no report comes after it."] | fixed | 8ace6ff77a99f602b310e80fc7fe505e20f4804c | 1 |  |  | I6 breaks when the caller of a revoke goes away. The key is gone at the first poll, the record goes only after the connections ended, and a dropped handler never reaches that step. A second revoke finds no device, so the record stays until a restart. |
| R-5 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/client-model/spec.md","Requirement: The core reports its presence"],"IF only the time of the last use changed, THEN it SHALL wait 10 seconds from the report before. It SHALL send nothing while nothing changes."] | fixed | 8ace6ff77a99f602b310e80fc7fe505e20f4804c | 1 |  |  | The scenario of the keys ends at 9 seconds with no report. A core that never sends a new time of the last use passes it, and no scenario or named test shows the silence while nothing changes, although the age grows all the time. |
| R-6 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/client-model/spec.md","Requirement: Another journal clears the positions"],"SHALL ignore each position of the person that belongs to another journal than its lines."] | fixed | 8ace6ff77a99f602b310e80fc7fe505e20f4804c | 1 |  |  | The presence watch and the event stream are independent, so the whole first message can reach the core before the Reset that gives the journal id. The core then ignores its positions, later messages hold only changes, and the marks stay. The planned test feeds only the good order. |
| R-7 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/device-presence/spec.md","Requirement: The positions belong to one journal"],"**WHEN** the server starts with a copy of the same journal whose last event has the number 60"] | fixed | 8ace6ff77a99f602b310e80fc7fe505e20f4804c | 1 |  | severity? blocker 0.64 | The drop at the start is tested only with 100 against 60. No test has a position equal to the last event or one past it. The design also does not put the check before Portal::start, whose sessions can append events first, so a stale position 61 could survive and hide a new line 61. |
| R-8 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/device-presence/spec.md","Requirement: A renamed world keeps its positions"],"A record whose current world has the old id SHALL get the new id."] | fixed | 8ace6ff77a99f602b310e80fc7fe505e20f4804c | 1 |  |  | The spec moves the current world of a record at a rename. D6 moves only the rows of the positions, D1 also keeps a current world for each open client, and no scenario or named test reads the current world after a rename. |
| R-9 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/device-presence/spec.md","Requirement: The server ignores a position that it cannot use"],"IF the current world of a report is unknown, THEN the record SHALL hold no current world."] | fixed | 8ace6ff77a99f602b310e80fc7fe505e20f4804c | 1 |  |  | No scenario and no named test reports an unknown current world. The scenario of the removed world reports only positions, so a server that stores the unknown id passes each planned test. |
| R-10 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/device-presence/spec.md","Requirement: The clock of the server gives the time of the last use"],"The server SHALL subtract the age from its own clock."] | fixed | 8ace6ff77a99f602b310e80fc7fe505e20f4804c | 1 |  |  | The age comes from the client, and the server subtracts it from its clock. No rule or test covers an age larger than the clock, an age of 0, or a client clock that went back, so the subtraction can overflow or give a time in the future. |
| R-11 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/telemetry/spec.md","Requirement: The span of a report ends early"],"IF the first report is bad, THEN the span SHALL have the status `error`. A later report SHALL make no span."] | fixed | 8ace6ff77a99f602b310e80fc7fe505e20f4804c | 1 |  |  | Two rules of the span have no scenario and no named test: the status error after a bad first report, and no span for a later report. The one scenario of the requirement sends one good report. The span ends early, so the usual path of `traced` does not give the status by itself. |
| R-12 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/telemetry/spec.md","Requirement: The telemetry holds no presence"],"reports the current world `alpha/aria` and the position 4711, and the server stops"] | fixed | 8ace6ff77a99f602b310e80fc7fe505e20f4804c | 1 |  |  | The position 4711 is past the last event of a small test journal, so the server drops it. The test then never sends a kept position through the raise, the write of the file and the watch, and a log line there would pass. |
| R-13 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/device-presence/spec.md","Requirement: The presence survives a restart"],"It SHALL write a change within one second, and at its stop."] | fixed | 8ace6ff77a99f602b310e80fc7fe505e20f4804c | 1 |  |  | The write within one second has no named test on a running server. The restart scenario stops the server, and the stop writes too, so a server that writes only at its stop passes it. |
| R-14 | 1 | 1 | should-fix | deviates-design | unmet-requirement | ["artifact",["design.md","D5: The file"],"with a `Kind` of its own: the `application_id` is the bytes `mupr`"] | fixed | 8ace6ff77a99f602b310e80fc7fe505e20f4804c | 1 |  | scope? in-change 0.83 | D5 gives the presence file the application_id `mupr`, which the pairing file of mu-remote already has. Each kind of private file has its own id, so the server cannot tell a pairing file from a presence file. |
| R-15 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D5: The file"],"The file is `<journal>.presence`, beside `<journal>.devices`."] | fixed | 8ace6ff77a99f602b310e80fc7fe505e20f4804c | 1 |  | severity? suggestion 0.63 | `<journal>.presence` is built the same way `device_file` builds `<journal>.devices`, and the design names no helper to reuse, so the plan leads to a second builder of a file beside the journal. |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/presence/.openspec.yaml | 6f382064d13e4b12aea97e07661231b76c8c8a56 |  |
| openspec/changes/presence/clarify.md | 9adebe50503bc68320dd023f19f449b3be9463d5 |  |
| openspec/changes/presence/design.md | 3206701ee5e029a44005bb26b778b3151b0d3390 |  |
| openspec/changes/presence/explore.md | b14b2417980800a930a63a4e506d08ebf68ccf44 |  |
| openspec/changes/presence/proposal.md | 8ce35ced25a53d7d5dd8598f78d31c97664b0537 |  |
| openspec/changes/presence/specs/api-access/spec.md | 744a693ac2ee3e61197d7920afefc99a0cab6238 |  |
| openspec/changes/presence/specs/client-config/spec.md | 17de0c30ae51fbc78ab65b41594c6f797fa3cc75 |  |
| openspec/changes/presence/specs/client-model/spec.md | 19eb8f4ae01547f999af6b7fa7ab1a13279a04d2 |  |
| openspec/changes/presence/specs/config-store/spec.md | efe0ffef36212c416d37efe9b183c57010a44375 |  |
| openspec/changes/presence/specs/device-pairing/spec.md | 79f8f55fdb28279a6668785263a53d637fc6baf0 |  |
| openspec/changes/presence/specs/device-presence/spec.md | 6d81d4fa0cf0de2276037e1e6629bf1ea1264944 |  |
| openspec/changes/presence/specs/telemetry/spec.md | 3113aff867cce21e03ee0610c07b9a1e549f7f50 |  |
| openspec/changes/presence/specs/terminal-client/spec.md | 96f8063d68df068b56271d9a422af5dc22f8a532 |  |
| openspec/changes/presence/tasks.md | sha256:dc4860dcadf5563e2c2e2fc3bd0926cf6ed6ce831fd7dd379ba99a1f868c8387 |  |
