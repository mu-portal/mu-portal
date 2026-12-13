---
verdict: changes-requested
phase: plan
reviewed_at: 2026-12-13T17:51:25+00:00
head: f9d46f60498cf10ad85f99e511cc53b4ff4ad38b
round: 1
next_id: 14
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
| Plan and then implement GitHub issue #447: complete names from the WHO list of the game | goal | A world describes the list of its game; mu asks for the list after a connect; The rows of a list give names; Names of a list rank after met names; The built-in types describe their lists |
| A new table `names.who` of a layer: the command (`command`), the pattern of the first line (`first`), of a name in a row (`row`, group 1 is the name), of the last line (`last`), and `auto`. | what-changes | A world describes the list of its game |
| After a connect, mu sends the command once, hidden. `/refresh-player-names` sends it again. | what-changes | mu asks for the list after a connect; The reply of a hidden command goes to an internal stream; The client can ask for the list again |
| mu reads the names of each `WHO` reply, hidden or typed. A typed `WHO` shows as before. | what-changes | The rows of a list give names; The reply of a hidden command goes to an internal stream |
| The lines of a hidden reply go to the internal stream `__player_names`. They stay in the journal. | what-changes | The reply of a hidden command goes to an internal stream; A reply has limits |
| A stream whose name starts with `__` is internal: only mu writes it, a rule or hook cannot name it, a wildcard of `showing` does not match it, and it is quiet with no notice and no `*` mark. | what-changes | An internal stream belongs to mu |
| Each event carries the names of a list apart from the names of pages, and completion ranks them after the others. | what-changes | The rows of a list give names; Names of a list rank after met names |
| A new call of the server API asks a world for its player list. | what-changes | The client can ask for the list again |
| The built-in types `tinymux`, `rhostmush`, `pennmush`, `aresmush` and `evennia` set `names.who`. | what-changes | The built-in types describe their lists |
| `mu world match --names` also prints the name of a row of a list. | what-changes | The rows of a list give names |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-1 | plan-approach,plan-edges | blocker | in-change | pap-1: D2 and I2 end a pending command only when a line arrives after its deadline. A refresh more than 10 seconds after a command that got no reply from a quiet game still finds it pending and sends nothing, with no error. The requirement says the command waits no more after 10 seconds.; ped-5: D2 checks the deadline only when a line comes, so a game that never answers and stays quiet leaves the command pending, and each /refresh-player-names after 10 s still sends nothing. | specs/player-names/spec.md > Requirement: A reply has limits — "A command whose first line does not come in 10 seconds SHALL wait no more." | pap-1: State in D2 and I2 that a refresh request also checks the deadline against its own time and drops a pending command past it, and add a session test to task 3.2: a refresh 10 seconds after a command that got no reply.; ped-5: Make the request path of the session check the deadline against tokio time before it refuses. In task 3.2, add a test in crates/mu-core/tests/connection.rs with a paused clock: refresh, no reply, advance 10 s plus 1 ms, refresh again, assert the game gets the command twice; at 10 s minus 1 ms assert it gets it once. |  |  | wrong-behaviour |
| R-2 | plan-edges | should-fix | in-change | A hook hands over built Streams, and RuleState::hooked refuses only notices and sent, so once the constant exists a hook that names __player_names gets no error. | specs/line-rules/spec.md > Requirement: An internal stream belongs to mu — "A rule that names one SHALL be refused as a bad stream name, and a hook that names one SHALL get an error." | Make RuleState::hooked in crates/mu-core/src/rules.rs refuse any name that starts with `__`, and add a_hook_cannot_name_an_internal_stream in crates/mu-core/tests/scripts.rs that sets the streams pages and the constant and asserts main plus one bad-name error. Plan it in task 1.1 or 3.1 with `cargo nextest run -p mu-core --test scripts --locked`. |  |  | unmet-requirement |
| R-3 | plan-edges | should-fix | in-change | The spec ends the wait on a disconnect, but task 3.1 names no test of a drop in the middle of a reply, so a pending reader that survives a reconnect would go unseen. | specs/player-names/spec.md > Requirement: A reply has limits — "A disconnect SHALL end the wait." | In task 3.1, add a test in crates/mu-core/tests/connection.rs: a world with no login and a names.who, refresh, the game sends the first line and one row and drops. After the reconnect, a row-shaped line has the stream main, and a new refresh sends the command. Verify with `cargo nextest run -p mu-core --test connection --locked`. |  |  | wrong-behaviour |
| R-4 | plan-edges | should-fix | in-change | The file journal builds each stored stream with StreamName::new, which refuses __player_names; task 1.1 verifies only mu-config and the session tests use MemoryJournal, so no test reads a hidden reply back from disk. | crates/mu-core/src/journal/file.rs:300 — ".map(StreamName::new)" | In task 1.1, make build() in crates/mu-core/src/journal/file.rs take the internal constant, add a unit test there that appends a NewEvent with the one stream __player_names and reads it back equal, and let new_events() give that stream too. Add `cargo nextest run -p mu-core --lib --locked` to the Verify of task 1.1. |  |  | wrong-behaviour |
| R-5 | plan-edges | should-fix | in-change | The client sets the `*` mark only for a world out of focus, so the scenario's world in focus is never marked and its test passes without the planned drop of internal streams. | crates/mu-tui/src/update.rs:2162 — "let unseen = model.focus != Some(index) && !is_anti_idle(event);" | In task 4.1, add a test in crates/mu-tui/tests/app.rs where a line of __player_names arrives for a world out of focus and assert that world has no `*` mark, with a line of main for the same world as a control that sets it. Verify with `cargo nextest run -p mu-tui --test app --locked`. |  |  | false-test |
| R-6 | plan-edges | should-fix | in-change | In the order scenario Cid comes last, and KnownNames already lists the newest name first, so the test passes with D6's two ranks missing. | specs/player-names/spec.md > Scenario: The order of completion — "a world whose `WHO` list holds `Ann` and `Bob`, after which `Cid` paged the player" | In task 4.2, add tests in crates/mu-tui/src/names.rs where Cid is met first and a list of the game then gives Ann and Bob, asserting Cid stays first; one where a listed name is later met and moves to the met rank; and one where a met name later listed stays met. Verify with `cargo nextest run -p mu-tui --locked`. |  |  | false-test |
| R-7 | plan-edges | should-fix | in-change | No task names both sides of the 500-line or the 10-second limit, and neither the spec nor I2 says whether the first line counts as line 1 of the 500. | specs/player-names/spec.md > Requirement: A reply has limits — "A reply SHALL end at its last line, after 500 lines from its first line, or 10 seconds after its first line." | State in I2 whether the first line is line 1. In task 2.1, add unit tests in crates/mu-core/src/who.rs that line 500 is in the reply and line 501 is outside, and that a line at exactly 10 s and one at 10 s plus 1 ms fall on the sides the design picks. Verify with `cargo nextest run -p mu-core --lib --locked`. |  |  | unmet-requirement |
| R-8 | plan-edges | should-fix | in-change | Task 1.1 claims the rule scenario, which runs `mu world list`, but its Verify runs only mu-config, which holds neither the rule parser nor the CLI; no other task places that scenario in a test. | tasks.md > 1. Streams and configuration — "Make sure that the unit tests of the stream names and the scenario tests of a rule, a wildcard and the exact name pass." | In task 1.1, write the rule scenario in crates/mu-cli/tests/worlds.rs, asserting stderr holds games/alpha.toml, chan and __player_names and the exit status is 1, and add `cargo nextest run -p mu-cli --test worlds --locked` to its Verify. Leave the wildcard and exact-name scenarios to task 4.1. |  |  | unmet-requirement |
| R-9 | plan-edges | should-fix | in-change | A rule with stream = "$1" takes its stream from game text through game_stream, and no planned test feeds it __player_names, so relaxing StreamName::new for the wire reader would let a game line into the internal stream with every test green. | crates/mu-core/src/rules.rs:126 — "fn game_stream(text: &str) -> Result<StreamName, &'static str> {" | Add a test in crates/mu-core/tests/scripts.rs, next to a_rule_never_puts_the_password_in_a_stream: a rule with stream = "$1" and a game line whose capture is __player_names. Assert the line has the stream main and one bad-name script error. Plan it in task 1.1 with `cargo nextest run -p mu-core --test scripts --locked`. |  |  | false-test |
| R-10 | plan-edges | should-fix | in-change | KnownNames drops the oldest name at 1000 whatever its kind, so a long list of the game can push out met names, and no task tests the bound with two kinds. | specs/player-names/spec.md > Requirement: Names of a list rank after met names — "The two kinds together SHALL hold at most 1000 names." | State in D6 which kind goes first at the bound, for example the oldest listed name before any met name. In task 4.2, add a test in crates/mu-tui/src/names.rs with 999 met names and 2 listed names that asserts which name drops at 1001. Verify with `cargo nextest run -p mu-tui --locked`. |  |  | wrong-behaviour |
| R-11 | plan-fit | should-fix | in-change | The new block reader is a second mechanism for a first-line, last-line, line-limit block. The rule capture in rules.rs already does this, and the design does not name it or say why it cannot serve. | design.md > D2: One block reader for the session and the finder — "A small state machine takes a plain line and a time and says: first line, row with or without a name, last line, or outs" | Move the open-block step of the rule capture (line count, end pattern, limit, end on a slow or failed match) to one type that RuleState::apply and who.rs both use, with the 10 seconds as an addition of who.rs. If it cannot serve, name the capture in D2 and in Reuse with the reason. |  |  | drift |
| R-12 | plan-fit | should-fix | in-change | Reuse has who.rs follow the match guard code of player_names.rs, which copies its per-pattern policy (panic text, pattern off on a slow or failed match) instead of calling it. | design.md > Reuse — "The block reader `crates/mu-core/src/who.rs` (new) follows the guard of matches in `crates/mu-core/src/player_names.rs`." | Say in Reuse that the guarded match of Patterns::sender (lines 64 to 88) becomes one function that Patterns::sender and the reader in who.rs both call. Do not write the policy a second time. |  |  | drift |
| R-13 | plan-approach | suggestion | in-change | Task 5.2 waits for the Evennia page forms change to merge and then rebases. That change is already merged and archived at head as evennia-page-names, so the wait and the rebase are stale. | tasks.md > 5. Built-in types and documentation — "After the Evennia page forms change merges, rebase, set `names.who` in `evennia.toml`" | Drop the wait and the rebase from task 5.2, or fold the evennia default into task 5.1. |  | severity? should-fix 0.62 |  |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | f9d46f60498cf10ad85f99e511cc53b4ff4ad38b | 9583c2eeeb4768ecb42c9d2c6c4e9b467e3754aacddd8ac4c3e7fbc38c36d45a | e1f93312635b | changes-requested | 13 | 0 | 0 | 0 |  |

## Judge

judge: 26 questions, 0.001 USD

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

- plan-approach: Each row of the requirement map was read against its decisions. Cited facts that hold at head: StreamName::new refuses a name that starts with `_` (BlockId::new); Pattern::new accepts `__player_names`; a system Input already shows in `sent` with no `*` mark (is_echo and is_anti_idle in crates/mu-tui/src/update.rs); NameFinder is one per subscription in crates/mu-server/src/service.rs; Names, check.rs, the anti-idle send, the `connect` entry and the Connect rpc exist as cited.
- plan-approach: The requirement map row of 'The client can ask for the list again' names only D5. The pending state that makes a second request send nothing is D3.
- plan-edges: I1: Only mu puts a line in a stream that starts with __ \| enforced at StreamName::new (crates/mu-config/src/layout/step.rs BlockId::new) for fixed and $1 rule streams; none for hooks (RuleState::hooked) \| boundary test: rule scenario planned with a Verify that cannot run it; none for hooks or $1 captures
- plan-edges: I2: A reply ends at its last line, at 500 lines or at the first line after 10 s \| enforced at crates/mu-core/src/who.rs (new) \| boundary test: unit tests named, edges unnamed
- plan-edges: I3: A line outside a reply keeps its streams and hooks \| enforced at crates/mu-core/src/session.rs \| boundary test: scenario A hidden reply between other lines (before and after both sides)
- plan-edges: I4: A merged names.who holds all of command, first, row and last or none, and row has group 1 \| enforced at crates/mu-core/src/world/check.rs \| boundary test: scenarios A part of the table and A row with no group
- plan-edges: I5: An event with __player_names round trips the wire and the journal \| enforced at Streams::from_wire and crates/mu-core/src/journal/file.rs build \| boundary test: wire unit test planned, journal none
- plan-edges: I6: A showing glob never matches a __ name unless it is that name \| enforced at crates/mu-config/src/stream.rs Pattern::matches \| boundary test: `*` only
- plan-edges: I7: A pending command stops waiting 10 s after it went out with no first line \| enforced at none on the request path \| boundary test: none
- plan-edges: I8: At most one hidden command waits per world \| enforced at the session (new) \| boundary test: scenario A second request
- plan-edges: I9: The client holds at most 1000 names, met before listed \| enforced at crates/mu-tui/src/names.rs truncate \| boundary test: none for two kinds
- plan-edges: I10: The hidden command goes once per connect, after the login line, only with a login and auto \| enforced at crates/mu-core/src/session.rs \| boundary test: the three connect scenarios
- plan-edges: Past 10 findings, a suggestion of category property-candidate: I6 is a predicate over every glob; extend the proptest in crates/mu-config/tests/stream.rs so that no pattern other than the exact name matches __player_names, with edges `_*`, `__*`, `?_player_names` and `__player_*`.
- plan-edges: Unlisted edge for the controller: the finder applies the 10-second limit to replayed journal events too; the design does not say whether the time is the event time or the wall clock, which differ on a catch-up.
- plan-edges: No enforcement point is a script, so no probe ran; every enforcement point is Rust code that only the test suite exercises.
- plan-fit: D4: two readers call StreamName::new today, Streams::from_wire (crates/mu-config/src/stream.rs:123) and the journal (crates/mu-core/src/journal/file.rs:300). One constructor in mu-config that accepts the internal constant would serve both.
- plan-fit: D4: the glob, the missing-output notice and the unseen mark all need the same test for an internal stream. One StreamName method would hold it, beside the quiet filter at crates/mu-tui/src/update.rs:2236.
- plan-fit: D1: the check of names.who.row is the compile and group-1 check of name_patterns (crates/mu-core/src/world/check.rs:208-214), which can become one function for both.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 1 | blocker | in-change | wrong-behaviour | ["artifact",["specs/player-names/spec.md","Requirement: A reply has limits"],"A command whose first line does not come in 10 seconds SHALL wait no more."] | fixed | 8bc18ca58638a87808123bfbe206c65d95d9c7a0 | 1 |  |  | pap-1: D2 and I2 end a pending command only when a line arrives after its deadline. A refresh more than 10 seconds after a command that got no reply from a quiet game still finds it pending and sends nothing, with no error. The requirement says the command waits no more after 10 seconds.; ped-5: D2 checks the deadline only when a line comes, so a game that never answers and stays quiet leaves the command pending, and each /refresh-player-names after 10 s still sends nothing. |
| R-2 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/line-rules/spec.md","Requirement: An internal stream belongs to mu"],"A rule that names one SHALL be refused as a bad stream name, and a hook that names one SHALL get an error."] | fixed | 8bc18ca58638a87808123bfbe206c65d95d9c7a0 | 1 |  |  | A hook hands over built Streams, and RuleState::hooked refuses only notices and sent, so once the constant exists a hook that names __player_names gets no error. |
| R-3 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/player-names/spec.md","Requirement: A reply has limits"],"A disconnect SHALL end the wait."] | fixed | 8bc18ca58638a87808123bfbe206c65d95d9c7a0 | 1 |  |  | The spec ends the wait on a disconnect, but task 3.1 names no test of a drop in the middle of a reply, so a pending reader that survives a reconnect would go unseen. |
| R-4 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["path","crates/mu-core/src/journal/file.rs",300] | fixed | 8bc18ca58638a87808123bfbe206c65d95d9c7a0 | 1 |  |  | The file journal builds each stored stream with StreamName::new, which refuses __player_names; task 1.1 verifies only mu-config and the session tests use MemoryJournal, so no test reads a hidden reply back from disk. |
| R-5 | 1 | 1 | should-fix | in-change | false-test | ["path","crates/mu-tui/src/update.rs",2162] | fixed | 8bc18ca58638a87808123bfbe206c65d95d9c7a0 | 1 |  |  | The client sets the `*` mark only for a world out of focus, so the scenario's world in focus is never marked and its test passes without the planned drop of internal streams. |
| R-6 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/player-names/spec.md","Scenario: The order of completion"],"a world whose `WHO` list holds `Ann` and `Bob`, after which `Cid` paged the player"] | fixed | 8bc18ca58638a87808123bfbe206c65d95d9c7a0 | 1 |  |  | In the order scenario Cid comes last, and KnownNames already lists the newest name first, so the test passes with D6's two ranks missing. |
| R-7 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/player-names/spec.md","Requirement: A reply has limits"],"A reply SHALL end at its last line, after 500 lines from its first line, or 10 seconds after its first line."] | fixed | 8bc18ca58638a87808123bfbe206c65d95d9c7a0 | 1 |  |  | No task names both sides of the 500-line or the 10-second limit, and neither the spec nor I2 says whether the first line counts as line 1 of the 500. |
| R-8 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["tasks.md","1. Streams and configuration"],"Make sure that the unit tests of the stream names and the scenario tests of a rule, a wildcard and the exact name pass."] | fixed | 8bc18ca58638a87808123bfbe206c65d95d9c7a0 | 1 |  |  | Task 1.1 claims the rule scenario, which runs `mu world list`, but its Verify runs only mu-config, which holds neither the rule parser nor the CLI; no other task places that scenario in a test. |
| R-9 | 1 | 1 | should-fix | in-change | false-test | ["path","crates/mu-core/src/rules.rs",126] | fixed | 8bc18ca58638a87808123bfbe206c65d95d9c7a0 | 1 |  |  | A rule with stream = "$1" takes its stream from game text through game_stream, and no planned test feeds it __player_names, so relaxing StreamName::new for the wire reader would let a game line into the internal stream with every test green. |
| R-10 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/player-names/spec.md","Requirement: Names of a list rank after met names"],"The two kinds together SHALL hold at most 1000 names."] | fixed | 8bc18ca58638a87808123bfbe206c65d95d9c7a0 | 1 |  |  | KnownNames drops the oldest name at 1000 whatever its kind, so a long list of the game can push out met names, and no task tests the bound with two kinds. |
| R-11 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D2: One block reader for the session and the finder"],"A small state machine takes a plain line and a time and says: first line, row with or without a name, last line, or outside."] | fixed | 8bc18ca58638a87808123bfbe206c65d95d9c7a0 | 1 |  |  | The new block reader is a second mechanism for a first-line, last-line, line-limit block. The rule capture in rules.rs already does this, and the design does not name it or say why it cannot serve. |
| R-12 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","Reuse"],"The block reader `crates/mu-core/src/who.rs` (new) follows the guard of matches in `crates/mu-core/src/player_names.rs`."] | fixed | 8bc18ca58638a87808123bfbe206c65d95d9c7a0 | 1 |  |  | Reuse has who.rs follow the match guard code of player_names.rs, which copies its per-pattern policy (panic text, pattern off on a slow or failed match) instead of calling it. |
| R-13 | 1 | 1 | suggestion | in-change |  | ["artifact",["tasks.md","5. Built-in types and documentation"],"After the Evennia page forms change merges, rebase, set `names.who` in `evennia.toml`"] | refuted | The task waits for the Evennia page forms change of issue #492 on fix/evennia-page-forms, not for evennia-page-names, which is a different archived change. |  |  | severity? should-fix 0.62 | Task 5.2 waits for the Evennia page forms change to merge and then rebases. That change is already merged and archived at head as evennia-page-names, so the wait and the rebase are stale. |
