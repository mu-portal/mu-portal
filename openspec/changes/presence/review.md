---
verdict: approve
phase: plan
reviewed_at: 2026-12-23T19:54:00+00:00
head: f06e28f518f738a252cf6fac7d89455e86c487ef
round: 2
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

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 43e4a4cc656add4f44783a79a96a9790ee70878f | f84445230d135d820fc6d304176e41a7ba093ae3bc4f2f3edaf4fc7019465b1a | b240769d02e3 | changes-requested | 15 | 0 | 0 | 0 |  |
| 2 | plan | check | f06e28f518f738a252cf6fac7d89455e86c487ef | f858caef912215f57a5dafe18accc851c8cdc74ecffeb067192e3e3ff9bc9828 | dca9c659ca3b | approve | 0 | 0 | 0 | 0 |  |

## Judge

judge: 0 questions, 0.000 USD

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.

## Verification runs

None.

## Dropped

None.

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
| openspec/changes/presence/clarify.md | d405b8558ce1d6d294f8c8a756f7f1c4f6d0080b |  |
| openspec/changes/presence/design.md | 12a7f3a0bc90ab1d5009ec3d50a5e9d5e00fdc59 |  |
| openspec/changes/presence/explore.md | b14b2417980800a930a63a4e506d08ebf68ccf44 |  |
| openspec/changes/presence/proposal.md | 69e49546555614cf480af2b51248e343275d6a7f |  |
| openspec/changes/presence/specs/api-access/spec.md | 744a693ac2ee3e61197d7920afefc99a0cab6238 |  |
| openspec/changes/presence/specs/client-config/spec.md | 483be3fe6fd2190ed035870b99e2aa5c9c6e681d |  |
| openspec/changes/presence/specs/client-model/spec.md | 3e54e2a4c586a42fa105e8e61d08ebe854085015 |  |
| openspec/changes/presence/specs/config-store/spec.md | efe0ffef36212c416d37efe9b183c57010a44375 |  |
| openspec/changes/presence/specs/device-pairing/spec.md | 79f8f55fdb28279a6668785263a53d637fc6baf0 |  |
| openspec/changes/presence/specs/device-presence/spec.md | d073d4bace3b1996a9c8a721bfee4305bdd3fae9 |  |
| openspec/changes/presence/specs/telemetry/spec.md | 94a517f572c60a686abf60cec061cb0a336c7f1f |  |
| openspec/changes/presence/specs/terminal-client/spec.md | 96f8063d68df068b56271d9a422af5dc22f8a532 |  |
| openspec/changes/presence/tasks.md | sha256:5a5339c2447cb0c196b1337e46d2f7520f7612e8dc522ac92f8bab03e02a6be8 |  |
