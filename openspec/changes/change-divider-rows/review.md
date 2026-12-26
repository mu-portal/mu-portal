---
verdict: changes-requested
phase: plan
reviewed_at: 2026-12-26T17:58:34+00:00
head: 70c47ac1214001dae3dba0bbc7c5f3b55ff9a34a
round: 1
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
| R-1 | plan-approach | blocker | deviates-design | After a crash of the server, the last event of a world can be one that the server recorded with no connection, such as the typed text `/connect`, a script error of the start or `settings changed, applied`. D4 then counts the loss from that event, so a world that was away for hours gets a loss of seconds and no reconnect row. Not covered lists only the failed first attempt. | specs/client-model/spec.md > Requirement: A line names a reconnect above it — "the world was away for 5 minutes or more in all since the last line of that world in that pane, the line SHALL carry a r"; scope basis: design.md > D4: The losses of a world are a sum — "The loss then starts at the last event of the world." | In D4, start the loss at the last event that the server records only while the world is connected: a connect, a login, a line, a prompt, a message or an input. Say that a typed text, an echo, a custom event and a script error do not move that time, and add a scenario with a typed `/connect` after a crash. |  |  | wrong-behaviour |
| R-2 | plan-edges | should-fix | in-change | D4 says that a loss with a negative length counts as 0, and no scenario or task passes a connect whose time is before its disconnect. A negative length would lower the sum of the world and hide a later real loss. | design.md > D4: The losses of a world are a sum — "A clock that went back gives a loss of 0." | Add to task 2.2 a test in crates/mu-model/tests/dividers.rs: an output of `pages` holds a page, the world disconnects at 20:00 and connects at 19:00, then is away for 5 minutes, and the next page comes. The page carries a reconnect with 5 minutes away. |  |  | wrong-behaviour |
| R-3 | plan-edges | should-fix | in-change | D4 takes a line of the game in the unknown state as a sign that the world is up, and no scenario or task tests it. The memory journal drops its oldest events, so a client can load a journal that starts in the middle of a connection. Without the rule, the first loss gives no reconnect. | design.md > D4: The losses of a world are a sum — "A line of the game in the state unknown means up, because the journal can start in the middle of a connection." | Add to task 2.2 a test in crates/mu-model/tests/dividers.rs: the journal starts with a line of the game and holds no connect, the world disconnects and connects 5 minutes later, and the line `connected` carries a reconnect. Pass a script line in place of the game line too, because a script can record one for a world that was never up. |  |  | wrong-behaviour |
| R-4 | plan-edges | should-fix | in-change | No task tests a configuration reply without `time_dividers`, the null case of D5. With plain boolean fields, as in `SeenRules`, a read of the absent message as its default turns both kinds off with an older server. | design.md > D5: The settings are in the configuration, and the client leaves a part out — "A reply without it keeps the last values, as for `seen`." | Add to task 2.3 a test in crates/mu-model/tests/dividers.rs: a first reply with no `time_dividers` gives a snapshot with both settings on, and after a reply with `date = false`, a reply with no `time_dividers` keeps `date` off. |  |  | wrong-behaviour |
| R-5 | plan-edges | should-fix | in-change | No planned test fails if `mu client` never gives its time zone to the core. `Setup::new` sets UTC, the scenario of the time zone sets the zone in the core alone, and the test of the built client in task 3.4 names no zone, so its row also shows in UTC. | design.md > D3: The program gives the time zone one time — "`Setup` gets `zone: jiff::tz::TimeZone`, and `Setup::new` sets UTC." | In task 3.4, start the client with `TZ` set through the `env` of `PtyClient::start_args`, and give the old journal two lines that are on one date in UTC and on two dates in that zone. Assert the date row between those two lines with the day of that zone. |  |  | false-test |
| R-6 | plan-edges | should-fix | in-change | No task tests the boundaries of a line store that goes over its capacity. The design keeps the boundary of the oldest line that is left and drops those of the dropped lines. The test of I1 runs through the interface, where a pane keeps 100,000 lines, so its cases do not reach the drop. | design.md > D2: The boundary is a field of the line — "The row of the oldest line that is left stays, because the boundary was true when the line came." | Add to task 2.2 a test in crates/mu-model/src/state/lines/tests.rs with a store of capacity 2 and a boundary on the lines 1 and 2. After the line 3, the line 2 still has its boundary and the map holds one entry. After the line 4, the map is empty. |  | severity? suggestion 0.70 | wrong-behaviour |
| R-7 | plan-edges | should-fix | in-change | The spec says that a time divider at the top stays there after new lines, and only the resize has a scenario. `keep_live` sets the anchor again after each new line, so a flag that goes with a new anchor is lost there, and the pane moves by one row. | specs/output-pane/spec.md > Requirement: A time divider scrolls as a row and counts as no line — "A time divider that is the top row SHALL stay the top row after a resize and after new lines." | Add to task 3.2 a test in crates/mu-tui/tests/app.rs, because `push` of a pane with no source does not reach `keep_live`: scroll until a time divider is the top row, let new lines of the game come, and assert that the top row is still that time divider. |  |  | unmet-requirement |
| R-8 | plan-edges | should-fix | in-change | No task tests a scroll to the top when the oldest line carries a boundary, which the design allows after the core drops the lines above it. `to_top` gives a line and byte 0, and D6 reads that position without the flag as the first text row, so the time divider stays hidden above the top. | design.md > Not covered — "The oldest line of a pane after the core dropped the lines above it. Its row stays, with no line above." | Say in D6 that `to_top` sets the flag if the oldest line has a time divider. Add to task 3.2 a test in crates/mu-tui/tests/pane.rs: trim a pane until its oldest line carries a boundary, call `to_top`, and assert that the top row is the time divider. |  |  | wrong-behaviour |
| R-9 | plan-fit | should-fix | deviates-design | `Reconnect.world` stores a second copy of `Line::owner`. In a shared pane both hold the world id of the same line, and both are absent elsewhere. | design.md > D2: The boundary is a field of the line — "`Reconnect { world: Option<String>, connected_ms: i64, other_day: bool, away_ms: i64 }`. The world is there only in a sh"; scope basis: design.md > D2: The boundary is a field of the line — "The world is there only in a shared pane, as `Line::owner` is." | Drop `world` from `Reconnect` in D2. The client names the reconnect from `Line::owner`, which is set exactly in a shared pane. The test of the scenario "A pane of two worlds" then asserts the owner of the line that carries the reconnect. |  |  | drift |
| R-10 | plan-fit | should-fix | deviates-design | The time zone is held twice, in the new `Setup::zone` and in the terminal `Model::zone`, set apart, although `run` already receives the core. | design.md > D3: The program gives the time zone one time — "`mu client` reads the zone of the system one time and gives it to the core and to `mu_tui::run`, which has read it alone"; scope basis: design.md > D3: The program gives the time zone one time — "gives it to the core and to `mu_tui::run`" | Give the zone only to `Setup`, and let the core hand it to its client (an accessor on `Core`, or a field of the snapshot). `Model::new` takes it from there, so `run` needs no zone argument and the test clients set it in one place. Without this, a client with a core in UTC and a model in another zone gives a divider date that differs from the search view. |  | scope? in-change 0.87 | drift |
| R-11 | plan-edges | suggestion | in-change | I2 looks only at the time dividers that are on the screen, so a pane that draws none also passes. A scroll back by some rows and forward by the same count is a round trip over an unbounded domain, and only one scenario with one row checks it. | design.md > Invariants — "For any lines, width, height and scroll, each time divider on the screen is directly above the first row of its line or " | Extend the `proptest` of I2 in crates/mu-tui/tests/pane.rs. Each line with a boundary whose first row is on the screen below the top row has its time divider directly above. A scroll back by n rows and forward by n rows gives the same top row, if the pane did not reach an end. |  |  |  |
| R-12 | plan-edges | suggestion | in-change | A connect whose time no calendar holds has no stated result. The scenario of such a time covers only a new date, and a reconnect also needs a clock time, a day to compare and a difference of two times, which can overflow. | specs/client-model/spec.md > Scenario: A time that no calendar holds — "a line comes whose time is the highest number of the format, and then another line of 2026-12-26" | Say in D4 that such a connect gives no reconnect and that the difference saturates, and add a case with the highest and the lowest time to crates/mu-model/tests/dividers.rs. Or list the input under Not covered. |  | severity? should-fix 0.69 |  |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 70c47ac1214001dae3dba0bbc7c5f3b55ff9a34a | 229093c88031090f3d92b6417d342c7b83cba90be20ad29421bbfeb599f0afe6 | 2e29ef67a59a | changes-requested | 12 | 0 | 0 | 0 |  |

## Judge

judge: 24 questions, 0.001 USD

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

- plan-approach: The goal says that the journal does not store the row and that a search and a quote do not see it. No requirement names the journal, the search or the quote. The intent map gives this part to `A boundary is a part of its line`, because it says that a boundary counts as no line, and the non-goals of design.md leave the journal and the API events as they are.
- plan-approach: The limit of 5 minutes for a reconnect narrows the goal. Q5 of clarify.md records the answer of the owner, so it is no deviation.
- plan-approach: The statement that pull request #889 edits the same pages was not checked, because the review reads only local files.
- plan-edges: I1: Pages and changes hold the same boundaries, and the line numbers have no gap \| enforced at crates/mu-model/src/state/lines.rs \| boundary test pages_and_changes_hold_the_same_boundaries, not at the capacity (ped-5)
- plan-edges: I2: A time divider is directly above its line or is the last row, and no cell has a position \| enforced at crates/mu-tui/src/pane.rs \| boundary test a_time_divider_is_at_its_line_for_any_size, one direction only (ped-8)
- plan-edges: I3: A time divider takes one row inside the text area for any width \| enforced at crates/mu-tui/src/time_divider.rs \| boundary test a_time_divider_stays_in_its_row, with scenarios at 44, 43, 33, 32, 12 and 10 columns
- plan-edges: I4: A reconnect shows only from 300,000 ms away \| enforced at crates/mu-model/src/state/dividers.rs \| boundary test exactly_5_minutes and less_than_5_minutes, both sides of the limit
- plan-edges: I5: The length of a loss is never negative \| enforced at crates/mu-model/src/state/dividers.rs \| boundary test none (ped-1)
- plan-edges: I6: The first line of an event in a pane carries no new date, and the first line of a world carries no reconnect \| enforced at crates/mu-model/src/state/dividers.rs \| boundary test a_line_of_the_next_day and the_first_connect_of_a_world
- plan-edges: I7: A journal that loads again gives the same boundaries \| enforced at the Reset in crates/mu-model/src/server.rs \| boundary test the_journal_loads_again
- plan-edges: I8: A reply with no time_dividers keeps the last values \| enforced at crates/mu-model/src/configure.rs \| boundary test none (ped-3)
- plan-edges: I9: The time zone of the core is the one that the client reads \| enforced at crates/mu-cli/src/client.rs \| boundary test none (ped-4)
- plan-edges: I10: A time divider at the top stays at the top after a resize and after new lines \| enforced at crates/mu-tui/src/pane.rs \| boundary test a_resize_with_a_time_divider_at_the_top, none for new lines (ped-6)
- plan-edges: I11: A layer with an unknown field or a value of the wrong type is bad \| enforced at crates/mu-config/src/layer.rs \| boundary test a_value_that_is_no_boolean and an_unknown_field_of_time_dividers
- plan-edges: I12: The time away is rounded down to one unit \| enforced at crates/mu-tui/src/time_divider.rs \| boundary test the_units_of_the_time_away, both sides of the hour and of the day
- plan-edges: The modified requirement `The fields of a client layer` only adds a table to its list and drops no check or scenario.
- plan-edges: The rows of the scenario `Each step of a narrow pane` have the widths that the scenario states: 44, 43, 33, 32 and 12.
- plan-edges: No enforcement script of the plan exists yet, so no script was run.
- plan-fit: The other rows of `## Reuse` name the closest patterns: sight.rs, entry_view::rule, draw_text and Profile::cut, Seen and SeenRules, the SourceBar theme part and the mu-model Rig. No library row of the OpenSpec context is broken: jiff is already in the workspace.
- plan-fit: D4 keeps its own per-world connection state beside `World` in state/session.rs, and names the reason. No finding.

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
| openspec/changes/change-divider-rows/design.md | d0a7a3d3a9dff75a449ae0834af744a9da6d4e07 |  |
| openspec/changes/change-divider-rows/explore.md | 5b2f8659f014d982c863660e03f5f181646ba3e1 |  |
| openspec/changes/change-divider-rows/proposal.md | 2eab933a689dd9f95b84fd5e387d8308cc762337 |  |
| openspec/changes/change-divider-rows/specs/client-config/spec.md | e259ab0f6e398ec650bf308b3b5df93fdcc67859 |  |
| openspec/changes/change-divider-rows/specs/client-model/spec.md | 9736f660893ece4f629cf0626c13817ad1873e5c |  |
| openspec/changes/change-divider-rows/specs/client-theme/spec.md | c9503c79ffff0659905325c861fa76b831b1afcb |  |
| openspec/changes/change-divider-rows/specs/output-pane/spec.md | dcd94bff82854735d357729ac26bcb286961a19e |  |
| openspec/changes/change-divider-rows/tasks.md | sha256:066013f1583045726210ea6a4a6f81379e33a7eb6e61a010da8916a6bfc50fb1 |  |
