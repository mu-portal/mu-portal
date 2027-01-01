---
verdict: approve
phase: plan
reviewed_at: 2027-01-01T05:23:29+00:00
head: 7575130a801e52c416aed55ef9f3ab8a890dcbe4
round: 2
next_id: 15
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
| a rule gets an action that tells the player about the line that it matched | goal | The field notify is a list of ways; A rule is a match part and actions; A line has the ways of each rule that applies; A capture has ways only on its first line; Only a new line has ways; The text of a notification is safe and short |
| The player chooses how: a notice in the client, the bell of the terminal, or a desktop notification through the escape sequences that terminals have for this | goal | The field notify is a list of ways; The way notice shows in the statusline; The line of the notice goes to an output for the notices; The alert bar and the statusline notice belong to a world; A line stays in the output where it arrived; The way bell rings the terminal; The client asks the terminal for OSC 99; The way desktop writes one notification |
| Which actions exist and what each does by default are decisions of the owner | goal | The field notify is a list of ways; The table notify turns each way off |
| A line rule gets the action `notify`. It lists the ways to tell the player about a line: `notice`, `bell` and `desktop`. | what-changes | The field notify is a list of ways; A rule is a match part and actions; A line has the ways of each rule that applies; A capture has ways only on its first line; The way notice shows in the statusline; The line of the notice goes to an output for the notices; The alert bar and the statusline notice belong to a world; A line stays in the output where it arrived; The way bell rings the terminal; The client asks the terminal for OSC 99; The way desktop writes one notification |
| The server finds the match one time, for a new line only, and tells each connected client. | what-changes | Only a new line has ways |
| Each client decides if it shows the notification. It shows none for a line that the player saw. | what-changes | A line waits two seconds before it notifies; A world notifies one time in ten seconds; A waiting line follows its world; The text of a notification is safe and short; The client core gives each notification one time |
| The client configuration gets the table `[notify]`, which turns a way off for a device. | what-changes | The table notify turns each way off; The fields of a client layer; mu config show prints the defaults of a table that the server does not send; A way that is off does not count |
| `mu world match` gets the flag `--notify`, which shows the ways of each line. | what-changes | `mu world match --notify` shows the ways of each line |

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
| 1 | plan | pass | e3a7ae1368fa7a89d9091043dd75e380b1f42a3a | c7f7e2cf8aed3b80ef58727ddca022cb55a1667026caca76117561e207475139 | 1d726330d2c6 | approve-with-notes | 14 | 0 | 0 | 0 |  |
| 2 | plan | check | 7575130a801e52c416aed55ef9f3ab8a890dcbe4 | d914ea3853120b47fb0c2ba56861089fd4ae4498f0fc1d88c76074e0f757df25 | 3647d6007b08 | approve | 0 | 0 | 0 | 0 |  |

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
| R-1 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D2: A rule with `notify` runs in the walk that finds the streams"],"So a capture that is open at a reload stays open, and its later lines do not notify."] | fixed | 9039bf6f8a3af4d08d69711697fd98b6e6771e6b | 1 |  |  | pap-1: D2 says the pass keeps an open capture of a notify rule over a reload. A reload with the same fingerprint runs no pass: it calls RuleState::follow, which keeps only captures of rules in routing(). D2 leaves a rule with only notify out of the fingerprint, so its open capture is lost at a change of a color or of notify, and a later line of the capture that matches the pattern notifies again.; ped-1: D2 lets the pass keep an open capture at a reload, but no pass runs when the fingerprint is the same. RuleState::follow then drops the capture of a rule that has only notify, so a later line of it that matches `pattern` gets ways. |
| R-2 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D6: The text comes from the text of the game, and not from a row of a pane"],"a sink of its own, which takes a tab as a space and drops each other control character"] | fixed | 9039bf6f8a3af4d08d69711697fd98b6e6771e6b | 1 |  |  | D6 lets a sink of walk drop each control character, but walk maps each character through a ControlMap before the sink gets it. The map writes a control character as U+FFFD unless its keep list names it, so the sink cannot tell a BEL from a U+FFFD that the game sent. |
| R-3 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/line-notifications/spec.md","Scenario: A line during a lost connection"],"the pane of `main` shows `Hi Aria`, and the client rings no bell"] | fixed | 9039bf6f8a3af4d08d69711697fd98b6e6771e6b | 1 |  |  | Task 2.2 is the only task for the lost connection scenario. It lands before the client can ring a bell (tasks 4.2 and 5.3) and waits for no time, so its "rings no bell" holds also with the defect. |
| R-4 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","D4: The waiting lines are a part of the client core"],"A seen line stays seen."] | fixed | 9039bf6f8a3af4d08d69711697fd98b6e6771e6b | 1 |  |  | No planned test has a line that is seen during the wait and not visible at its end. Each seen scenario keeps the pane visible up to the end, so a core that asks only at the due time, or that loses the mark at a Reset, passes them all. |
| R-5 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D4: The waiting lines are a part of the client core"],"When a replay gives the event again with other streams, the waiting line takes them."] | fixed | 9039bf6f8a3af4d08d69711697fd98b6e6771e6b | 1 |  |  | D4 gives a waiting line the new streams of its replay, and no planned test checks it. With the old streams, a line that moved into a visible pane gives no unseen mark and still notifies, which breaks I3. |
| R-6 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/line-notifications/spec.md","Scenario: Another client shows the line"],"the server tells it that the player read the stream `main` of `alpha/aria` up to the event 10"] | fixed | 9039bf6f8a3af4d08d69711697fd98b6e6771e6b | 1 |  |  | The only test of the read position uses the position equal to the event. No test has a position that must not hide the line: one below the event, or a higher one of another journal. |
| R-7 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D5: One function decides when a world notifies"],"an older copy of the same journal drops the lines after its end"] | fixed | 9039bf6f8a3af4d08d69711697fd98b6e6771e6b | 1 |  |  | D5 drops the waiting lines past the end of an older copy of the same journal. The planned test another_journal_drops_the_lines names only another journal, so this limit has no test. |
| R-8 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D9: The probe learns one more kind of answer"],"which starts with ESC `]` and ends with ESC `\\\\` or BEL"] | fixed | 9039bf6f8a3af4d08d69711697fd98b6e6771e6b | 1 |  |  | D9 takes an answer that ends with BEL, and no planned test names that end. The late path then must end on the key Ctrl+G and not on Alt+`\\`, and a miss swallows the keys of the player up to the answer to DA1. |
| R-9 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D6: The text comes from the text of the game, and not from a row of a pane"],"which takes a tab as a space and drops each other control character"] | fixed | 9039bf6f8a3af4d08d69711697fd98b6e6771e6b | 1 |  |  | D6 reuses ansi::walk so that a sink drops control characters, but walk applies its ControlMap first, and a control character with no keep entry reaches the sink as U+FFFD. The sink cannot drop it as D6 says, so the text can keep U+FFFD where the scenario 'Colors and control characters' expects 'Hi Aria'. |
| R-10 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","Reuse"],"The action follows `stream` in `crates/mu-core/src/rules.rs`."] | fixed | 9039bf6f8a3af4d08d69711697fd98b6e6771e6b | 1 |  |  | notify takes a word or a list of words, as stream does, and the design only says that the action follows stream. No shared reader is named, so the string-or-list parse of templates() gets a second copy. |
| R-11 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Risks / Trade-offs"],"The guide says which terminals document which sequence, and tells the user of tmux to add `bell`."] | fixed | 9039bf6f8a3af4d08d69711697fd98b6e6771e6b | 1 |  |  | The mitigation for a terminal that shows nothing rests on two statements of the guide that no task asks for: which terminals document which sequence, and the advice to add bell in tmux. |
| R-12 | 1 | 1 | suggestion | in-change |  | ["path","crates/mu-config/src/ansi.rs",41] | fixed | 9039bf6f8a3af4d08d69711697fd98b6e6771e6b | 1 |  | scope? beyond-scope 0.70; severity? should-fix 0.75 | `walk` gives its sink U+FFFD for a control character, so the sink of D6 cannot tell it from a U+FFFD that the line holds. A line with a real U+FFFD can then lose a character that the pane shows. |
| R-13 | 1 | 1 | suggestion | in-change |  | ["path","crates/mu-tui/src/probe.rs",266] | fixed | 9039bf6f8a3af4d08d69711697fd98b6e6771e6b | 1 |  | scope? beyond-scope 0.85; severity? should-fix 0.72 | An OSC sequence longer than PENDING_MAX has no rule. The framer today drops the rest of each long sequence that is no APC as a CSI, up to the first final byte, so the rest of an OSC would be input. |
| R-14 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D5: One function decides when a world notifies"],"If a world leaves the list, its waiting lines go, and so does its time."] | fixed | 9039bf6f8a3af4d08d69711697fd98b6e6771e6b | 1 |  | severity? should-fix 0.66 | A world that leaves the list and comes back within 10 seconds loses the time of its last notification, so it can notify again before the limit of I4. Neither a scenario nor Not covered names this. |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/line-notify/.openspec.yaml | ae3090f23fc540ca6724cb63749995d14dd89d22 |  |
| openspec/changes/line-notify/clarify.md | c3828e2cc57e7e029acc58512bbbd7dafec03399 |  |
| openspec/changes/line-notify/design.md | 8e998bee851b224118561dba7ebdcaf1b1ca2bcd |  |
| openspec/changes/line-notify/explore.md | a56efd38b83954bc1d854f02636e46d178a3d0d8 |  |
| openspec/changes/line-notify/proposal.md | 108239ad88f290af67d58e400122d8c606a7056f |  |
| openspec/changes/line-notify/specs/client-config/spec.md | 1e15f86edf83280d50ec8609a300d36f1c6b6b5c |  |
| openspec/changes/line-notify/specs/client-layout/spec.md | d925ea4592266183227b1f02f281da57a6f99ca1 |  |
| openspec/changes/line-notify/specs/client-notices/spec.md | bae335c83ec9168e3e7df14ed0d70ed1f4bd1096 |  |
| openspec/changes/line-notify/specs/config-store/spec.md | 83fcbe0d78d993741f67b8a6ef6dc37c8fb14242 |  |
| openspec/changes/line-notify/specs/line-notifications/spec.md | 117e1c2dd72076bdfd2ec4e0f318ae4f72522840 |  |
| openspec/changes/line-notify/specs/line-rules/spec.md | 51d516626f186936cada60726f8c36887b701a93 |  |
| openspec/changes/line-notify/tasks.md | sha256:b7fd00428f070c46d681a8ca58446efc724ae72018656a719a5a26567376db99 |  |
