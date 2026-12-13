---
verdict: approve
phase: plan
reviewed_at: 2026-12-13T18:34:49+00:00
head: 9eae94a059107ac08f3baf7ac7ecc3fad35c04e0
round: 2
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

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | f9d46f60498cf10ad85f99e511cc53b4ff4ad38b | 9583c2eeeb4768ecb42c9d2c6c4e9b467e3754aacddd8ac4c3e7fbc38c36d45a | e1f93312635b | changes-requested | 13 | 0 | 0 | 0 |  |
| 2 | plan | check | 9eae94a059107ac08f3baf7ac7ecc3fad35c04e0 | d81e92f349878d482ea879bcf1cf5b60c248bac91aa89b1400a0a330554e909b | 6ac078055bda | approve | 0 | 0 | 0 | 0 |  |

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
