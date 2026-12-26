---
verdict: approve
phase: plan
reviewed_at: 2026-12-26T18:17:14+00:00
head: a8ee9485a7d9e1b56f27099ca796bdbc5050da4c
round: 2
next_id: 13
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

None.

## Intent

| item | source | requirements |
|---|---|---|
| When a boundary lies between two adjacent lines of an output, the client draws a divider row between them. | goal | A time divider stands above a line with a boundary; The words of a time divider; A narrow pane shortens a time divider |
| A boundary of this change is that the date changed. | goal | A line names a new date above it |
| A boundary of this change is that the connection to the game was lost between the two lines. | goal | A line names a reconnect above it |
| Each output finds its own boundaries from the lines that it shows. | goal | Each pane finds its own boundaries |
| A divider row is not a line. The journal does not store it, a search, a quote and a selection do not see it, and it has no line number. | goal | A boundary is a part of its line; A time divider holds no text to select; A time divider scrolls as a row and counts as no line |
| A theme part of its own sets its style. | goal | The time divider has a style |
| The client model finds each boundary between two lines of a pane one time, when the lower line comes. It gives the boundary to the client as a part of that line. | what-changes | A line names a new date above it; A line names a reconnect above it; Each pane finds its own boundaries; A boundary is a part of its line |
| The terminal client draws a time divider directly above that line: one row over the width of the pane, with the date, the reconnect or both. | what-changes | A time divider stands above a line with a boundary; The words of a time divider; A narrow pane shortens a time divider; A time divider scrolls as a row and counts as no line; A time divider holds no text to select |
| A new table `[time-dividers]` of a client layer turns each kind off. | what-changes | The table time-dividers turns each kind of time divider off; The fields of a client layer |
| A new theme part `time-divider` styles the row. | what-changes | The time divider has a style |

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
| 1 | plan | pass | 70c47ac1214001dae3dba0bbc7c5f3b55ff9a34a | 229093c88031090f3d92b6417d342c7b83cba90be20ad29421bbfeb599f0afe6 | 2e29ef67a59a | changes-requested | 12 | 0 | 0 | 0 |  |
| 2 | plan | check | a8ee9485a7d9e1b56f27099ca796bdbc5050da4c | 0c4b09f09ed59cfd3813dfbbefe9af38f58cdbdd8d8a144f4a3fd25ede34de4e | 6d2303f2bdc6 | approve | 0 | 0 | 0 | 0 |  |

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
| R-1 | 1 | 1 | blocker | deviates-design | wrong-behaviour | ["artifact",["specs/client-model/spec.md","Requirement: A line names a reconnect above it"],"the world was away for 5 minutes or more in all since the last line of that world in that pane, the line SHALL carry a reconnect"] | fixed | ca8d0f37dd5bf2bd09af2cde68a3d80f5acd46b3 | 1 |  |  | After a crash of the server, the last event of a world can be one that the server recorded with no connection, such as the typed text `/connect`, a script error of the start or `settings changed, applied`. D4 then counts the loss from that event, so a world that was away for hours gets a loss of seconds and no reconnect row. Not covered lists only the failed first attempt. |
| R-2 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D4: The losses of a world are a sum"],"A clock that went back gives a loss of 0."] | fixed | ca8d0f37dd5bf2bd09af2cde68a3d80f5acd46b3 | 1 |  |  | D4 says that a loss with a negative length counts as 0, and no scenario or task passes a connect whose time is before its disconnect. A negative length would lower the sum of the world and hide a later real loss. |
| R-3 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D4: The losses of a world are a sum"],"A line of the game in the state unknown means up, because the journal can start in the middle of a connection."] | fixed | ca8d0f37dd5bf2bd09af2cde68a3d80f5acd46b3 | 1 |  |  | D4 takes a line of the game in the unknown state as a sign that the world is up, and no scenario or task tests it. The memory journal drops its oldest events, so a client can load a journal that starts in the middle of a connection. Without the rule, the first loss gives no reconnect. |
| R-4 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D5: The settings are in the configuration, and the client leaves a part out"],"A reply without it keeps the last values, as for `seen`."] | fixed | ca8d0f37dd5bf2bd09af2cde68a3d80f5acd46b3 | 1 |  |  | No task tests a configuration reply without `time_dividers`, the null case of D5. With plain boolean fields, as in `SeenRules`, a read of the absent message as its default turns both kinds off with an older server. |
| R-5 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","D3: The program gives the time zone one time"],"`Setup` gets `zone: jiff::tz::TimeZone`, and `Setup::new` sets UTC."] | fixed | ca8d0f37dd5bf2bd09af2cde68a3d80f5acd46b3 | 1 |  |  | No planned test fails if `mu client` never gives its time zone to the core. `Setup::new` sets UTC, the scenario of the time zone sets the zone in the core alone, and the test of the built client in task 3.4 names no zone, so its row also shows in UTC. |
| R-6 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D2: The boundary is a field of the line"],"The row of the oldest line that is left stays, because the boundary was true when the line came."] | fixed | ca8d0f37dd5bf2bd09af2cde68a3d80f5acd46b3 | 1 |  | severity? suggestion 0.70 | No task tests the boundaries of a line store that goes over its capacity. The design keeps the boundary of the oldest line that is left and drops those of the dropped lines. The test of I1 runs through the interface, where a pane keeps 100,000 lines, so its cases do not reach the drop. |
| R-7 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/output-pane/spec.md","Requirement: A time divider scrolls as a row and counts as no line"],"A time divider that is the top row SHALL stay the top row after a resize and after new lines."] | fixed | ca8d0f37dd5bf2bd09af2cde68a3d80f5acd46b3 | 1 |  |  | The spec says that a time divider at the top stays there after new lines, and only the resize has a scenario. `keep_live` sets the anchor again after each new line, so a flag that goes with a new anchor is lost there, and the pane moves by one row. |
| R-8 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","Not covered"],"The oldest line of a pane after the core dropped the lines above it. Its row stays, with no line above."] | fixed | ca8d0f37dd5bf2bd09af2cde68a3d80f5acd46b3 | 1 |  |  | No task tests a scroll to the top when the oldest line carries a boundary, which the design allows after the core drops the lines above it. `to_top` gives a line and byte 0, and D6 reads that position without the flag as the first text row, so the time divider stays hidden above the top. |
| R-9 | 1 | 1 | should-fix | deviates-design | drift | ["artifact",["design.md","D2: The boundary is a field of the line"],"`Reconnect { world: Option<String>, connected_ms: i64, other_day: bool, away_ms: i64 }`. The world is there only in a shared pane, as `Line::owner` is."] | fixed | ca8d0f37dd5bf2bd09af2cde68a3d80f5acd46b3 | 1 |  |  | `Reconnect.world` stores a second copy of `Line::owner`. In a shared pane both hold the world id of the same line, and both are absent elsewhere. |
| R-10 | 1 | 1 | should-fix | deviates-design | drift | ["artifact",["design.md","D3: The program gives the time zone one time"],"`mu client` reads the zone of the system one time and gives it to the core and to `mu_tui::run`, which has read it alone until now."] | refuted | The owner agreed: an accessor on the core puts a type of jiff into the interface that a generated binding for the Mac app cannot carry. mu client reads the zone one time and gives it to both, and the test of task 3.4 fails if one of them does not get it. |  |  | scope? in-change 0.87 | The time zone is held twice, in the new `Setup::zone` and in the terminal `Model::zone`, set apart, although `run` already receives the core. |
| R-11 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Invariants"],"For any lines, width, height and scroll, each time divider on the screen is directly above the first row of its line or is the last row of the screen, and no cell of it has a position."] | fixed | ca8d0f37dd5bf2bd09af2cde68a3d80f5acd46b3 | 1 |  |  | I2 looks only at the time dividers that are on the screen, so a pane that draws none also passes. A scroll back by some rows and forward by the same count is a round trip over an unbounded domain, and only one scenario with one row checks it. |
| R-12 | 1 | 1 | suggestion | in-change |  | ["artifact",["specs/client-model/spec.md","Scenario: A time that no calendar holds"],"a line comes whose time is the highest number of the format, and then another line of 2026-12-26"] | fixed | ca8d0f37dd5bf2bd09af2cde68a3d80f5acd46b3 | 1 |  | severity? should-fix 0.69 | A connect whose time no calendar holds has no stated result. The scenario of such a time covers only a new date, and a reconnect also needs a clock time, a day to compare and a difference of two times, which can overflow. |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/change-divider-rows/.openspec.yaml | 3f9b797b4406230cbd62dfe2ee8456556aedfc88 |  |
| openspec/changes/change-divider-rows/clarify.md | bd53e962168aa7e2c990911053bc07deb1ff43f5 |  |
| openspec/changes/change-divider-rows/design.md | 0b3117e05a6e159f411a855bda3786402635da61 |  |
| openspec/changes/change-divider-rows/explore.md | 5b2f8659f014d982c863660e03f5f181646ba3e1 |  |
| openspec/changes/change-divider-rows/proposal.md | 5b0163f220ed28ddc240b9bac6c28ec091104ca2 |  |
| openspec/changes/change-divider-rows/specs/client-config/spec.md | e259ab0f6e398ec650bf308b3b5df93fdcc67859 |  |
| openspec/changes/change-divider-rows/specs/client-model/spec.md | 66ce0158cbace21a4877923f0d51062e6fec006a |  |
| openspec/changes/change-divider-rows/specs/client-theme/spec.md | c9503c79ffff0659905325c861fa76b831b1afcb |  |
| openspec/changes/change-divider-rows/specs/output-pane/spec.md | 0197ae5c88c9d5bb3b6971bc9ff2f9c463745da9 |  |
| openspec/changes/change-divider-rows/tasks.md | sha256:3acc79682bf4e5c1d136b29bf2076fa64468622634c56e379aab0ff2c6bf0c5d |  |
