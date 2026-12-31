---
verdict: changes-requested
phase: plan
reviewed_at: 2026-12-31T00:21:14+00:00
head: 1de99cacc4a8bfd507437ab10caf97756d91ef06
round: 1
next_id: 18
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
| Issue #985: what counts as an IC line. The new definition is a decision of the owner. | goal | A request can ask for only the IC lines; The text of a login is not IC; The answer to a command is not IC; An empty line is IC only between two IC lines; The first rule with ic that matches decides; The exclude patterns of a world drop its lines; The limits of a call count the lines that a pattern drops |
| The text around a login is no longer IC: the login screen, and the lines in the first 2 seconds after the login. | what-changes | The text of a login is not IC |
| The answer to a command is no longer IC: a line that comes less than 1 second after a line that the player sent. If the sent line was a scene command, such as a pose, `say` or `@emit`, the lines after it stay IC. | what-changes | The answer to a command is not IC; A sent line matches a scene command by its mark or its first word; The scene commands of the built-in types |
| A line rule gets the action `ic`. `ic = false` says that a line is not IC, and `ic = true` keeps a line that a later rule names. | what-changes | The field ic of a rule is true or false; A rule with ic takes no until; The first rule with ic that matches decides; A rule is a match part and actions; A pattern that fails counts as no match; The exclude patterns of one call have a time limit |
| The built-in types get a rule for the connect notices. `aresmush` also gets one for `<OOC>`. | what-changes | A default rule finds each connect notice; A default rule finds the OOC talk of AresMUSH; The line rules of the built-in types |
| An empty line is IC only between two IC lines. | what-changes | An empty line is IC only between two IC lines |
| The new table `ic` of a layer holds the two times and the list of the scene commands. | what-changes | The table ic sets what counts as an IC line; The items of ic.commands; The scene commands of the layers add up; The scene commands of the built-in types; Built-in types set only quirks and line rules; The tables of a layer |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-1 | plan-approach | blocker | in-change | D2 keeps the login screen of an attempt that dropped before its login as IC, because the next connect or disconnect after it is a disconnect. The requirement takes that line out, because it lies between a disconnect and the next connect. | specs/line-search/spec.md > Requirement: The text of a login is not IC — "if it came between a disconnect of its world, or the start of its journal, and the next connect" | In D2, look for the next connect within the 500 rows and pass over a disconnect. Then let the last connect or disconnect before the line decide. Add the case disconnect, screen, disconnect, screen, connect to the tests of task 4.2. |  | severity? should-fix 0.63 | wrong-behaviour |
| R-2 | plan-edges | blocker | deviates-design | The login screen of an attempt that ends before the login is IC under D2. The session records its lines and then a second disconnect, so the next connect or disconnect after them is a disconnect. The requirement says that they are not IC, because they lie between a disconnect and the next connect. The same rule gives IC for a login screen whose connect is not in the journal yet. No scenario and no item of Not covered names either case. | specs/line-search/spec.md > Requirement: The text of a login is not IC — "A line of the game SHALL NOT be an IC line if it came between a disconnect of its world, or the start of its journal, an"; scope basis: design.md > D2: A window holds the events around the line as small rows — "If the next connect or disconnect within the 500 rows is a connect, the line can be part of a login screen." | Change D2: a line whose last connect or disconnect is a disconnect is text of a login, whatever comes after it. Only a line with neither before it needs the event after it. Add a scenario with a connect, `Bob waves.`, a disconnect, `Welcome back.`, a disconnect, `Welcome back.` and a connect, and one that ends after the first `Welcome back.`. Add the unit test `a_login_that_failed` to task 4.2. |  | scope? in-change 0.66; severity? should-fix 0.60 | unmet-requirement |
| R-3 | plan-approach | should-fix | in-change | The plan says that a login screen always comes before the connect event. For a world with no stored login the session records the connect at once, so the screen comes after it, and with login_ms = 0 the screen is IC. | proposal.md > Choices that the owner notices — "A login screen is never IC, also with `login_ms = 0`." | Limit the claim in proposal.md to a world with a stored login. Add a world that logs in by hand to Not covered: only ic.login_ms after the connect covers its screen, and its typed login line is an ordinary sent line. |  |  | wrong-behaviour |
| R-4 | plan-approach | should-fix | in-change | The worst case of the window reads is not 75,000 rows. A page can have 200 lines, and each line that the window drops also starts a window, up to 20,000 lines in one call. No decision counts these rows against the limit of the call. | design.md > Risks / Trade-offs — "so a page of 100 lines reads about 75,000 rows more in the worst case" | State in D2 a limit for the window rows of one whole call, and stop the call with its next place when it is reached. Correct the worst case in the risk, and let ic_search_cost measure a word whose lines the window drops. |  |  | unmet-requirement |
| R-5 | plan-approach | should-fix | in-change | The migration plan says that an older build refuses the table ic, but it gives no step to go back. An older build also refuses a rule that has ic beside another action, and a bad configuration stops the start of the server. | design.md > Migration Plan — "An older build that reads the new configuration refuses the table `ic`, as it refuses each unknown field." | Add the rollback step to the Migration Plan: before the older build starts, remove each table ic and each field ic of a rule from the files of the layers. |  |  | wrong-behaviour |
| R-6 | plan-edges | should-fix | in-change | No task tests the limit of 500 events after a line. Task 4.5 gives the property test of I2 only small pages and steps, and names no journal that is longer than the limit. A verdict that uses each row that the window happens to hold passes, although a search from the newest line then finds a connect that a search from the oldest line does not. | proposal.md > Choices that the owner notices — "A login screen counts up to 500 events before its connect." | Add the unit test `the_edge_of_a_long_login_screen` to task 4.2: with the connect as the 500th event after a line the line is not IC, and as the 501st it is IC, from the newest and from the oldest line. In task 4.5, make the limits of the window parameters, so that the property test passes each of them with a short journal. |  |  | false-test |
| R-7 | plan-edges | should-fix | in-change | No planned test has the events of a second world among the events of a window. The requirement counts only a line sent to the same world. The journal in memory also counts each row of another world against the step, and the journal file does not, so a window can end earlier in memory. | specs/line-search/spec.md > Requirement: The answer to a command is not IC — "after the last line that the player sent to that world SHALL NOT be an IC line, unless that sent line is a scene command" | Add the unit test `a_command_to_another_world` to task 4.3: the player sends `who` to `beta/bryn`, and 100 ms later `alpha/aria` gets a pose, which is IC in a search of one world and of each world. In task 4.5, give the property test two worlds. Let `a_window_has_a_limit` put rows of a second world between the line and its connect, for both journals. |  |  | false-test |
| R-8 | plan-edges | should-fix | in-change | The scenario for a line that mu sends has no line of the player before it. A build that keeps the line of mu as the last sent line, and then finds no answer, passes the scenario. It then gives the answer to `who` as IC when an anti-idle command or a line of a script follows `who`. No scenario has a line of a script. | specs/line-search/spec.md > Requirement: The answer to a command is not IC — "A line that mu or a script sent SHALL NOT count." | Extend `a_line_that_mu_sends_by_itself` in task 4.3 and its scenario: the player sends `who`, mu sends `@@` 50 ms later and a script sends `:nods.` 50 ms after that, and the line of the game 100 ms later is not IC. |  |  | false-test |
| R-9 | plan-edges | should-fix | in-change | No scenario and no task tests a search with `ic.answer_ms = 0`. The proposal says that 0 turns the time off, and only `login_ms` has a scenario for it. The line can have the same time as the sent line, and a clock that goes back also gives the time 0, so `0 < 0` is the edge. | proposal.md > Choices that the owner notices — "The value 0 turns its time off." | Add the scenario `An answer time of zero` and the unit test `an_answer_time_of_zero` to task 4.3: with `ic.answer_ms = 0`, a line with the time of `who` and a line with a time 5 seconds before it are both IC. |  |  | wrong-behaviour |
| R-10 | plan-edges | should-fix | in-change | The one scenario for the limit of `ic = true` uses an exclude pattern, which runs before the rules. A drop test that keeps a line at once on `ic = true` and asks no window passes it, and brings back the login text and the answers. | specs/line-rules/spec.md > Requirement: The first rule with ic that matches decides — "`ic = true` SHALL change nothing else that says that a line is not IC." | Add the scenario `A true value and the answer to a command` and a unit test in `crates/mu-core/src/ic.rs` to task 4.3: a rule with `ic = true` matches a line 100 ms after `who`, and the line is not IC. Do the same for a line in the first `ic.login_ms` after a connect in task 4.2. |  |  | false-test |
| R-11 | plan-edges | should-fix | in-change | No scenario and no task tests the limits of the name in `mux-connect`: 1 to 64 characters, and eight characters that it cannot hold. Each notice in the scenarios has the name `Bob`, so a rule with no limit passes. | specs/world-config/spec.md > Requirement: A default rule finds each connect notice — "The name SHALL be 1 to 64 characters with no `,`, `:`, `=`," | Add the test `the_edges_of_the_name_of_a_notice` to task 6.2: `mux-connect` of each type matches a notice with a name of 1 and of 64 letters `é`, and not one with no name, with 65 letters, or with one of the eight characters in the name. |  |  | wrong-behaviour |
| R-12 | plan-edges | should-fix | in-change | Task 6.2 asks that each built-in rule keeps the line in `main`, but its command runs only tests of `mu-cli`. The proof is `the_built_in_rules_keep_main` in `mu-core`. That test asks for a `stream` with `main` in each rule, so it fails for `mux-connect` and `mux-ooc`, which set no stream, although the line stays in `main`. | tasks.md > 6. The built-in types — "Make sure that each built-in rule keeps the line in `main`. Verify with `cargo nextest run -p mu-cli --test search --tes" | Name `the_built_in_rules_keep_main` in task 6.2, let it take a rule with no `stream`, and add `-p mu-core` to the command. |  |  | false-test |
| R-13 | plan-fit | should-fix | in-change | The window of D2 must decide again which line has the one stream main, a rule that SearchRequest::takes holds inline; the design names no shared predicate. | design.md > D2: A window holds the events around the line as small rows — "a line of `main` with text, an empty line of `main`, or another event" | Say in D2 and Reuse that the one-stream-main test of SearchRequest::takes becomes a function that both takes and the window call. Classify game and sent lines of the window with LineKinds::holds. |  |  | drift |
| R-14 | plan-fit | should-fix | in-change | The ic.commands checks have the same limits as names.commands (32 items, 1 to 32 characters), but the design says to follow those checks, not to call them. | design.md > Reuse — "The checks of the table follow `check_name_commands` and `check_quote_numbers` in `crates/mu-core/src/world/check.rs`." | Say that the ic.commands check calls check_name_items for the count, and takes the 1-to-32 length check of one command out of check_name_commands so that both call it. Only the refused characters differ. |  |  | drift |
| R-15 | plan-edges | suggestion | in-change | No scenario and no item of Not covered says what holds for a line whose clock is before the clock of the last connect or login line. The requirement for a sent line gives that time as 0, and the one for a login does not. | specs/line-search/spec.md > Requirement: The text of a login is not IC — "A line that came less than `ic.login_ms` milliseconds after the last connect, or after the last login line, SHALL NOT be" | Say in the requirement that such a time counts as 0, and add a unit test for it to task 4.2. |  |  |  |
| R-16 | plan-fit | suggestion | in-change | Rules::ic repeats the cut and filter of Rules::styles; only the test for the action differs. | design.md > D4: `Rules::ic` gives the rules that decide, as `Rules::styles` does — "`Rules::ic` gives each rule with `ic`, and each rule with `stop` before the last one of them" | Give Rules one private helper that takes the action test as its parameter and returns the deciding rules, and call it from styles and ic. |  |  |  |
| R-17 | plan-fit | suggestion | in-change | The 0 to 10000 checks of ic.answer_ms and ic.login_ms would repeat the range loop of check_quote_numbers. | design.md > Reuse — "The checks of the table follow `check_name_commands` and `check_quote_numbers`" | Take the loop of check_quote_numbers into a helper whose parameter is the list of (field, value, maximum), and call it for both tables. |  |  |  |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 1de99cacc4a8bfd507437ab10caf97756d91ef06 | ae0d21d9d7c84f8cbde66a482170f0b964540aab169c3847147ec30fbe706a1a | 5d5ccc0d9367 | changes-requested | 17 | 0 | 0 | 0 |  |

## Judge

judge: 34 questions, 0.001 USD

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

- plan-approach: The test the_built_in_rules_keep_main in crates/mu-core/tests/world_config.rs asks each built-in rule for a stream main. The rules mux-connect and mux-ooc have no stream, so that test needs a change. Task 6.2 runs only the tests of mu-cli.
- plan-approach: The commands and the notices of the five servers were not checked against their sources. Task 1.1 does that before the work.
- plan-edges: I1: An IC line is only a line of the game whose one stream is main \| enforced at crates/mu-core/src/journal.rs, SearchRequest::takes \| boundary test a_search_for_ic_lines_reads_only_main, exists in the contract tests
- plan-edges: I2: The IC lines do not depend on the direction, the page or the step \| enforced at crates/mu-core/src/ic.rs, planned \| boundary test each_way_to_search_gives_the_same_lines, planned in task 4.5, see ped-2 and ped-3
- plan-edges: I3: No match and no verdict runs under the lock of the journal \| enforced at search_dropping in crates/mu-core/src/journal.rs \| boundary test a_match_outside_the_lock, exists in the contract tests. The window reads the journal inside the verdict, so a verdict under the lock would also block each test of the window
- plan-edges: I4: A read for the window takes at most 20,000 rows on each side \| enforced at crates/mu-core/src/ic.rs, planned \| boundary test a_window_has_a_limit, planned in task 4.5. The task does not state its values, so it needs row 20,000 and row 20,001
- plan-edges: I5: A rule with only ic changes no stream \| enforced at Rule::only_styles in crates/mu-core/src/rules.rs, planned \| boundary test a_rule_with_ic_changes_no_stream, planned in task 3.1
- plan-edges: I6: ic.answer_ms and ic.login_ms are 0 to 10000 \| enforced at the checks of the layer, planned \| boundary test the_edges_of_the_ic_times, planned in task 2.1
- plan-edges: I7: ic.commands holds at most 32 texts of 1 to 32 characters in each layer \| enforced at the checks of the layer, planned \| boundary tests the_edges_of_a_scene_command and the_edges_of_the_scene_commands, planned in task 2.1
- plan-edges: I8: A rule never has both ic and until, and ic is true or false \| enforced at Rule::compile, planned \| boundary tests an_ic_on_a_capture and an_ic_that_is_no_truth_value, planned in task 3.1
- plan-edges: I9: The text of a login is never IC \| enforced at crates/mu-core/src/ic.rs, planned \| boundary tests at 1999 ms, at 2000 ms and at 0 in task 4.2, none for a failed login, see ped-1
- plan-edges: I10: The answer to a command is never IC \| enforced at crates/mu-core/src/ic.rs, planned \| boundary tests at 999 ms and at 1000 ms in task 4.3, none for the value 0, see ped-5
- plan-edges: I11: An empty line is IC only between two IC lines \| enforced at crates/mu-core/src/ic.rs, planned \| boundary tests an_empty_line_in_a_pose, a_page_between_two_paragraphs and an_empty_line_at_the_end, planned in task 4.4
- plan-edges: I12: The matches of a call have one sum of 1000 ms and one limit of 250 ms \| enforced at DropTest in crates/mu-core/src/rules.rs \| boundary tests a_pattern_of_a_rule_counts_too and a_slow_rule_with_ic_is_off_for_the_rest_of_the_call, planned in task 3.2
- plan-edges: I13: The lists of the layers add up, and an item counts one time in any case \| enforced at accumulate_scene_commands in crates/mu-core/src/world/resolve.rs, planned \| boundary tests of task 2.2
- plan-edges: I14: A built-in type sets no time of the table ic \| enforced at the schema Quirks, planned \| boundary test a_built_in_type_sets_no_ic_time, planned in task 6.1
- plan-edges: No modified requirement drops a scenario of the main specs. No enforcement point is a script, so no probe ran.
- plan-fit: The library rows of openspec/config.yaml name no crate or helper that a component of the design replaces.
- plan-fit: Reuse rows for the window reads, the drop test walk, the Ic value, the join of the lists, the built-in type table, the way of the values to a search, has_visible_text and the measurement example name fitting patterns.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 1 | blocker | in-change | wrong-behaviour | ["artifact",["specs/line-search/spec.md","Requirement: The text of a login is not IC"],"if it came between a disconnect of its world, or the start of its journal, and the next connect"] | fixed | ba6b082a2398e418414ba5ab9985d60473e2f897 | 1 |  | severity? should-fix 0.63 | D2 keeps the login screen of an attempt that dropped before its login as IC, because the next connect or disconnect after it is a disconnect. The requirement takes that line out, because it lies between a disconnect and the next connect. |
| R-2 | 1 | 1 | blocker | deviates-design | unmet-requirement | ["artifact",["specs/line-search/spec.md","Requirement: The text of a login is not IC"],"A line of the game SHALL NOT be an IC line if it came between a disconnect of its world, or the start of its journal, and the next connect."] | fixed | ba6b082a2398e418414ba5ab9985d60473e2f897 | 1 |  | scope? in-change 0.66; severity? should-fix 0.60 | The login screen of an attempt that ends before the login is IC under D2. The session records its lines and then a second disconnect, so the next connect or disconnect after them is a disconnect. The requirement says that they are not IC, because they lie between a disconnect and the next connect. The same rule gives IC for a login screen whose connect is not in the journal yet. No scenario and no item of Not covered names either case. |
| R-3 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["proposal.md","Choices that the owner notices"],"A login screen is never IC, also with `login_ms = 0`."] | fixed | ba6b082a2398e418414ba5ab9985d60473e2f897 | 1 |  |  | The plan says that a login screen always comes before the connect event. For a world with no stored login the session records the connect at once, so the screen comes after it, and with login_ms = 0 the screen is IC. |
| R-4 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","Risks / Trade-offs"],"so a page of 100 lines reads about 75,000 rows more in the worst case"] | fixed | ba6b082a2398e418414ba5ab9985d60473e2f897 | 1 |  |  | The worst case of the window reads is not 75,000 rows. A page can have 200 lines, and each line that the window drops also starts a window, up to 20,000 lines in one call. No decision counts these rows against the limit of the call. |
| R-5 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","Migration Plan"],"An older build that reads the new configuration refuses the table `ic`, as it refuses each unknown field."] | fixed | ba6b082a2398e418414ba5ab9985d60473e2f897 | 1 |  |  | The migration plan says that an older build refuses the table ic, but it gives no step to go back. An older build also refuses a rule that has ic beside another action, and a bad configuration stops the start of the server. |
| R-6 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["proposal.md","Choices that the owner notices"],"A login screen counts up to 500 events before its connect."] | fixed | ba6b082a2398e418414ba5ab9985d60473e2f897 | 1 |  |  | No task tests the limit of 500 events after a line. Task 4.5 gives the property test of I2 only small pages and steps, and names no journal that is longer than the limit. A verdict that uses each row that the window happens to hold passes, although a search from the newest line then finds a connect that a search from the oldest line does not. |
| R-7 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/line-search/spec.md","Requirement: The answer to a command is not IC"],"after the last line that the player sent to that world SHALL NOT be an IC line, unless that sent line is a scene command"] | fixed | ba6b082a2398e418414ba5ab9985d60473e2f897 | 1 |  |  | No planned test has the events of a second world among the events of a window. The requirement counts only a line sent to the same world. The journal in memory also counts each row of another world against the step, and the journal file does not, so a window can end earlier in memory. |
| R-8 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/line-search/spec.md","Requirement: The answer to a command is not IC"],"A line that mu or a script sent SHALL NOT count."] | fixed | ba6b082a2398e418414ba5ab9985d60473e2f897 | 1 |  |  | The scenario for a line that mu sends has no line of the player before it. A build that keeps the line of mu as the last sent line, and then finds no answer, passes the scenario. It then gives the answer to `who` as IC when an anti-idle command or a line of a script follows `who`. No scenario has a line of a script. |
| R-9 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["proposal.md","Choices that the owner notices"],"The value 0 turns its time off."] | fixed | ba6b082a2398e418414ba5ab9985d60473e2f897 | 1 |  |  | No scenario and no task tests a search with `ic.answer_ms = 0`. The proposal says that 0 turns the time off, and only `login_ms` has a scenario for it. The line can have the same time as the sent line, and a clock that goes back also gives the time 0, so `0 < 0` is the edge. |
| R-10 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/line-rules/spec.md","Requirement: The first rule with ic that matches decides"],"`ic = true` SHALL change nothing else that says that a line is not IC."] | fixed | ba6b082a2398e418414ba5ab9985d60473e2f897 | 1 |  |  | The one scenario for the limit of `ic = true` uses an exclude pattern, which runs before the rules. A drop test that keeps a line at once on `ic = true` and asks no window passes it, and brings back the login text and the answers. |
| R-11 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/world-config/spec.md","Requirement: A default rule finds each connect notice"],"The name SHALL be 1 to 64 characters with no `,`, `:`, `=`,"] | fixed | ba6b082a2398e418414ba5ab9985d60473e2f897 | 1 |  |  | No scenario and no task tests the limits of the name in `mux-connect`: 1 to 64 characters, and eight characters that it cannot hold. Each notice in the scenarios has the name `Bob`, so a rule with no limit passes. |
| R-12 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["tasks.md","6. The built-in types"],"Make sure that each built-in rule keeps the line in `main`. Verify with `cargo nextest run -p mu-cli --test search --test world_config --locked`."] | fixed | ba6b082a2398e418414ba5ab9985d60473e2f897 | 1 |  |  | Task 6.2 asks that each built-in rule keeps the line in `main`, but its command runs only tests of `mu-cli`. The proof is `the_built_in_rules_keep_main` in `mu-core`. That test asks for a `stream` with `main` in each rule, so it fails for `mux-connect` and `mux-ooc`, which set no stream, although the line stays in `main`. |
| R-13 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D2: A window holds the events around the line as small rows"],"a line of `main` with text, an empty line of `main`, or another event"] | fixed | ba6b082a2398e418414ba5ab9985d60473e2f897 | 1 |  |  | The window of D2 must decide again which line has the one stream main, a rule that SearchRequest::takes holds inline; the design names no shared predicate. |
| R-14 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","Reuse"],"The checks of the table follow `check_name_commands` and `check_quote_numbers` in `crates/mu-core/src/world/check.rs`."] | fixed | ba6b082a2398e418414ba5ab9985d60473e2f897 | 1 |  |  | The ic.commands checks have the same limits as names.commands (32 items, 1 to 32 characters), but the design says to follow those checks, not to call them. |
| R-15 | 1 | 1 | suggestion | in-change |  | ["artifact",["specs/line-search/spec.md","Requirement: The text of a login is not IC"],"A line that came less than `ic.login_ms` milliseconds after the last connect, or after the last login line, SHALL NOT be an IC line either."] | fixed | ba6b082a2398e418414ba5ab9985d60473e2f897 | 1 |  |  | No scenario and no item of Not covered says what holds for a line whose clock is before the clock of the last connect or login line. The requirement for a sent line gives that time as 0, and the one for a login does not. |
| R-16 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D4: `Rules::ic` gives the rules that decide, as `Rules::styles` does"],"`Rules::ic` gives each rule with `ic`, and each rule with `stop` before the last one of them"] | fixed | ba6b082a2398e418414ba5ab9985d60473e2f897 | 1 |  |  | Rules::ic repeats the cut and filter of Rules::styles; only the test for the action differs. |
| R-17 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Reuse"],"The checks of the table follow `check_name_commands` and `check_quote_numbers`"] | fixed | ba6b082a2398e418414ba5ab9985d60473e2f897 | 1 |  |  | The 0 to 10000 checks of ic.answer_ms and ic.login_ms would repeat the range loop of check_quote_numbers. |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/ic-lines/.openspec.yaml | 8e6b5c131a343fcb2783a83c5e2e777ab7b08f17 |  |
| openspec/changes/ic-lines/clarify.md | c3828e2cc57e7e029acc58512bbbd7dafec03399 |  |
| openspec/changes/ic-lines/design.md | 6f86011759b5bb9d6554d7c21e9fb0fbc06e4f2c |  |
| openspec/changes/ic-lines/explore.md | e2eea9de6ababf4f2edff328ca9e98783e89d2a7 |  |
| openspec/changes/ic-lines/proposal.md | 624aaf861e9e03d33422bc47a50479ca3f05c3d4 |  |
| openspec/changes/ic-lines/specs/line-rules/spec.md | 44a609371728a703d05082bbe4e16ee28915b1ed |  |
| openspec/changes/ic-lines/specs/line-search/spec.md | 79841a2d0a707d1d175cfce8b2dcd03cc4e2d9de |  |
| openspec/changes/ic-lines/specs/world-config/spec.md | 82469a9bbb31a5fcbb0256130737eace8e40d159 |  |
| openspec/changes/ic-lines/tasks.md | sha256:97559d902d405501e979547e9e78c80b072caee8317f60ea1b8af70132ecf863 |  |
