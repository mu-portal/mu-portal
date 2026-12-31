---
verdict: approve
phase: plan
reviewed_at: 2026-12-31T01:38:27+00:00
head: 34411732d8cb0e9c9048afc10194c9e6f2b23ec8
round: 3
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

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 1de99cacc4a8bfd507437ab10caf97756d91ef06 | ae0d21d9d7c84f8cbde66a482170f0b964540aab169c3847147ec30fbe706a1a | 5d5ccc0d9367 | changes-requested | 17 | 0 | 0 | 0 |  |
| 2 | plan | check | 6a09cb3a882262d25a22dabbadd4d41aa467592a | ce6b4ea5b0a334ba172a9a5706838f4ab7918dba7d5962511088f3a9da719627 | 2adc99bc6ca4 | approve | 0 | 0 | 0 | 0 |  |
| 3 | plan | check | 34411732d8cb0e9c9048afc10194c9e6f2b23ec8 | 1fe8596209f9506ad6011834ee928bfa7601f74f43cdde5655dc07d83f225f53 | 23407a563391 | approve | 0 | 0 | 0 | 0 |  |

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
| openspec/changes/ic-lines/design.md | 634d32495d5f9d263dcb2bd60d77676603068e10 |  |
| openspec/changes/ic-lines/explore.md | c96ed70fec604de2eccf2be2b2685ef4df65a901 |  |
| openspec/changes/ic-lines/proposal.md | f0e23214eef36a706cd4b7637baa6fec8a9dd606 |  |
| openspec/changes/ic-lines/specs/line-rules/spec.md | 1b42226ee44e33beef0ca566a5065df5672289cd |  |
| openspec/changes/ic-lines/specs/line-search/spec.md | 0ca876aead6d8750318cbfb4297010a3029fe6ab |  |
| openspec/changes/ic-lines/specs/world-config/spec.md | 774b2bc2ca8e2cf0ccd50ea189bff6d0a3689493 |  |
| openspec/changes/ic-lines/tasks.md | sha256:5fae7348f1fb701f7200c3ac4092b6fd162a149d48d42d4bf08c6a90027d9858 |  |
