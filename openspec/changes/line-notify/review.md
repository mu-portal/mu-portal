---
verdict: approve-with-notes
phase: plan
reviewed_at: 2027-01-01T05:18:24+00:00
head: e3a7ae1368fa7a89d9091043dd75e380b1f42a3a
round: 1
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
| R-1 | plan-approach,plan-edges | should-fix | in-change | pap-1: D2 says the pass keeps an open capture of a notify rule over a reload. A reload with the same fingerprint runs no pass: it calls RuleState::follow, which keeps only captures of rules in routing(). D2 leaves a rule with only notify out of the fingerprint, so its open capture is lost at a change of a color or of notify, and a later line of the capture that matches the pattern notifies again.; ped-1: D2 lets the pass keep an open capture at a reload, but no pass runs when the fingerprint is the same. RuleState::follow then drops the capture of a rule that has only notify, so a later line of it that matches `pattern` gets ways. | design.md > D2: A rule with `notify` runs in the walk that finds the streams — "So a capture that is open at a reload stays open, and its later lines do not notify." | pap-1: Say in D2 how RuleState::follow carries the open capture of a rule with only notify, for example by the name of the rule beside the pairs of routing(). Let the test of task 1.3 hold an open capture of a rule with only notify over a change that keeps the fingerprint.; ped-1: In D2 and task 1.3, name RuleState::follow as the place that carries the captures of rules with only notify, by the name and an equal match part, because routing() leaves them out. State the cases of a_capture_stays_open_over_a_change_of_another_rule_with_notify: the open capture is of a rule with only `notify` and `until`, another rule changes its `notify`, and the next line of the capture matches `pattern` and has no way. |  |  | wrong-behaviour |
| R-2 | plan-approach | should-fix | in-change | D6 lets a sink of walk drop each control character, but walk maps each character through a ControlMap before the sink gets it. The map writes a control character as U+FFFD unless its keep list names it, so the sink cannot tell a BEL from a U+FFFD that the game sent. | design.md > D6: The text comes from the text of the game, and not from a row of a pane — "a sink of its own, which takes a tab as a space and drops each other control character" | Name in D6 the map that the function gives to walk so that a control character reaches the sink as itself, or say that walk gets a form with no map. Or say that the sink drops each U+FFFD, also one that the game sent. |  |  | wrong-behaviour |
| R-3 | plan-edges | should-fix | in-change | Task 2.2 is the only task for the lost connection scenario. It lands before the client can ring a bell (tasks 4.2 and 5.3) and waits for no time, so its "rings no bell" holds also with the defect. | specs/line-notifications/spec.md > Scenario: A line during a lost connection — "the pane of `main` shows `Hi Aria`, and the client rings no bell" | In task 2.2, assert that the event that the client reads after the new connection has no way. In task 5.4, extend a_line_during_a_lost_connection in crates/mu-cli/tests/line_notify.rs: with `notify = ["bell", "desktop"]`, send a second matching line after the new connection, read up to its notification, and assert one BEL in all and a text with no `(+1 more)`. |  |  | false-test |
| R-4 | plan-edges | should-fix | in-change | No planned test has a line that is seen during the wait and not visible at its end. Each seen scenario keeps the pane visible up to the end, so a core that asks only at the due time, or that loses the mark at a Reset, passes them all. | design.md > D4: The waiting lines are a part of the client core — "A seen line stays seen." | Add to task 4.2 the test a_seen_line_stays_seen in crates/mu-model/tests/notifications.rs: the window has the focus at the time 500 and loses it at 1000, and no notification comes at 2000. Add a second case with a Reset of the streams at 1200, after which the line is still seen. |  |  | false-test |
| R-5 | plan-edges | should-fix | in-change | D4 gives a waiting line the new streams of its replay, and no planned test checks it. With the old streams, a line that moved into a visible pane gives no unseen mark and still notifies, which breaks I3. | design.md > D4: The waiting lines are a part of the client core — "When a replay gives the event again with other streams, the waiting line takes them." | Add to task 4.5 the test a_waiting_line_takes_its_new_streams in crates/mu-model/tests/notifications.rs: the window has the focus, the line waits in the stream `me` that no visible pane shows, a Reset of the streams replays it in `main`, whose pane is visible, and no notification comes. |  |  | wrong-behaviour |
| R-6 | plan-edges | should-fix | in-change | The only test of the read position uses the position equal to the event. No test has a position that must not hide the line: one below the event, or a higher one of another journal. | specs/line-notifications/spec.md > Scenario: Another client shows the line — "the server tells it that the player read the stream `main` of `alpha/aria` up to the event 10" | Add to task 4.2 the test a_read_position_that_does_not_cover_the_line in crates/mu-model/tests/notifications.rs with two cases: the position 9 for the event 10, and the position 10 with the id of another journal. In each case the bell comes at the time 2000. |  |  | false-test |
| R-7 | plan-edges | should-fix | in-change | D5 drops the waiting lines past the end of an older copy of the same journal. The planned test another_journal_drops_the_lines names only another journal, so this limit has no test. | design.md > D5: One function decides when a world notifies — "an older copy of the same journal drops the lines after its end" | Add to task 4.5 the test an_older_copy_of_the_journal_drops_the_lines_after_its_end in crates/mu-model/tests/notifications.rs: the events 10 and 11 wait, a Reset gives the same journal with the last event 10, and only the event 10 notifies, with no `(+1 more)`. |  |  | wrong-behaviour |
| R-8 | plan-edges | should-fix | in-change | D9 takes an answer that ends with BEL, and no planned test names that end. The late path then must end on the key Ctrl+G and not on Alt+`\\`, and a miss swallows the keys of the player up to the answer to DA1. | design.md > D9: The probe learns one more kind of answer — "which starts with ESC `]` and ends with ESC `\\` or BEL" | In task 5.2, let an_osc_99_answer in crates/mu-tui/tests/probe.rs and an_osc_answer_cut_at_each_byte in crates/mu-tui/tests/update.rs run with both ends, ESC `\\` and BEL. After the end of the answer, a key `x` of the player reaches the editor. |  |  | wrong-behaviour |
| R-9 | plan-fit | should-fix | in-change | D6 reuses ansi::walk so that a sink drops control characters, but walk applies its ControlMap first, and a control character with no keep entry reaches the sink as U+FFFD. The sink cannot drop it as D6 says, so the text can keep U+FFFD where the scenario 'Colors and control characters' expects 'Hi Aria'. | design.md > D6: The text comes from the text of the game, and not from a row of a pane — "which takes a tab as a space and drops each other control character" | Say in D6 how the drop works with the existing walk. For example, take `mu_config::ansi::plain` (the SCREEN map, which already writes a tab as a space) and drop U+FFFD, and state that a U+FFFD of the game goes too. The other way is to let ControlMap express a drop. Then use `hidden_in` through the existing `crate::text::clean`. |  |  | wrong-behaviour |
| R-10 | plan-fit | should-fix | in-change | notify takes a word or a list of words, as stream does, and the design only says that the action follows stream. No shared reader is named, so the string-or-list parse of templates() gets a second copy. | design.md > Reuse — "The action follows `stream` in `crates/mu-core/src/rules.rs`." | Name in D2 and `## Reuse` one function that reads a string or a list of strings, taken out of templates() with the field name as its argument, and call it for stream and notify. Keep the word check and the count limit with each caller. |  |  | drift |
| R-11 | plan-approach | suggestion | in-change | The mitigation for a terminal that shows nothing rests on two statements of the guide that no task asks for: which terminals document which sequence, and the advice to add bell in tmux. | design.md > Risks / Trade-offs — "The guide says which terminals document which sequence, and tells the user of tmux to add `bell`." | Add both statements to the read check of task 6.1. |  |  |  |
| R-12 | plan-edges | suggestion | in-change | `walk` gives its sink U+FFFD for a control character, so the sink of D6 cannot tell it from a U+FFFD that the line holds. A line with a real U+FFFD can then lose a character that the pane shows. | crates/mu-config/src/ansi.rs:41 — "self.sink.char(self.map.map(char::from(byte)));" | Say in D6 how the sink learns of a control character, and add a line with a tab, a BEL and a real U+FFFD to colors_and_control_characters in task 4.1, or list the loss under Not covered. |  | scope? beyond-scope 0.70; severity? should-fix 0.75 |  |
| R-13 | plan-edges | suggestion | in-change | An OSC sequence longer than PENDING_MAX has no rule. The framer today drops the rest of each long sequence that is no APC as a CSI, up to the first final byte, so the rest of an OSC would be input. | crates/mu-tui/src/probe.rs:266 — "_ => Skip::Csi," | Name in D9 a state of Skip for an OSC, which ends at ESC `\\` or BEL, and add a case of PENDING_MAX + 1 bytes to task 5.2, or list the input under Not covered. |  | scope? beyond-scope 0.85; severity? should-fix 0.72 |  |
| R-14 | plan-edges | suggestion | in-change | A world that leaves the list and comes back within 10 seconds loses the time of its last notification, so it can notify again before the limit of I4. Neither a scenario nor Not covered names this. | design.md > D5: One function decides when a world notifies — "If a world leaves the list, its waiting lines go, and so does its time." | Keep the time of a world that left until its 10 seconds end, or list the case under Not covered. |  | severity? should-fix 0.66 |  |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | e3a7ae1368fa7a89d9091043dd75e380b1f42a3a | c7f7e2cf8aed3b80ef58727ddca022cb55a1667026caca76117561e207475139 | 1d726330d2c6 | approve-with-notes | 14 | 0 | 0 | 0 |  |

## Judge

judge: 28 questions, 0.001 USD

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

- plan-approach: The standing requirement 'An info notice shows in the statusline' of client-notices says that each info notice that is no reply is also a line in the outputs that show the stream notices. An output main with no show shows that stream, and the new requirement gives it no line. The delta does not change that standing requirement. This is left to the plan-fit lens.
- plan-approach: An answer to the OSC 99 query that comes whole after the probe does not reach the editor: parse_osc of termina 0.4.0 refuses the number 99. So the item of 'Not covered' about a late answer agrees with 'No byte of the answer SHALL reach the editor'.
- plan-approach: The pages of the terminals that explore.md cites were not opened, because this agent has no network tool. Task 5.1 reads them again before the work depends on them.
- plan-edges: I1: An event that a journal reads has no way \| enforced at crates/mu-core/src/journal.rs and journal/file.rs (planned, 2.1) \| boundary test the_journal_keeps_no_way, for both journals
- plan-edges: I2: A change of notify changes no fingerprint \| enforced at Rules::fingerprint through routing(), which already leaves out a rule with no stream \| boundary test notify_is_no_part_of_the_fingerprint. Good cases are a rule with only notify that comes, and one that goes
- plan-edges: I3: A line that the player saw gives no notification \| enforced at crates/mu-model/src/state.rs \| boundary test the_player_looks_at_the_pane, which covers only a steady view: see ped-3 and ped-4
- plan-edges: I4: Two notifications of one world are 10 seconds apart, and a line counts one time \| enforced at state/notify.rs (planned, 4.3) \| boundary test each_line_counts_one_time and five_lines_in_a_short_time. See ped-9 for a world that leaves and comes back
- plan-edges: I5: The text has no control character and at most 200 characters \| enforced at state/notify.rs (planned, 4.1) \| boundary test the_longest_text with 200 and 201, and the_text_is_safe_for_any_line
- plan-edges: I6: No byte of an OSC 99 answer reaches the editor \| enforced at late_replies.rs (planned, 5.2) \| boundary test an_osc_answer_cut_at_each_byte. See ped-7 for the end BEL
- plan-edges: I7: notify is never an empty list, an unknown word or another type \| enforced at Rule::compile (planned, 1.2) \| boundary test an_unknown_way, an_empty_list_of_ways, a_way_that_is_no_word
- plan-edges: I8: A later line of a capture never has a way from its rule \| enforced at RuleState::apply and RuleState::follow \| boundary test match_notify_a_capture. See ped-1 for a reload
- plan-edges: I9: A client waits 2 seconds before it notifies \| enforced at state/notify.rs \| boundary test nobody_sees_the_line, at 1999 and 2000
- plan-edges: I10: A notification is given to the client one time \| enforced at take_notifications (planned, 4.2) \| boundary test a_client_takes_a_notification, with a second take
- plan-edges: I11: The notice shows for 5 seconds \| enforced at state/notices.rs (exists) \| boundary test a_notice_of_another_world, at 6999 and 7000
- plan-edges: I12: The id of an OSC 99 notification is its own in this client \| enforced at the model of mu-tui (planned, 5.3) \| boundary test a_second_id
- plan-edges: I13: The world name starts with a letter and has no control character \| enforced at is_part in crates/mu-config/src/world_name.rs (exists), read \| boundary test existing rule, not planned here
- plan-edges: I14: A newer client skips a way that it does not know (D3) \| enforced at the conversion of the event (planned, 2.2) \| boundary test none. A unit test with an unknown enum value would hold it
- plan-edges: An answer to OSC 99 that comes whole after the probe does not reach the editor: parse_osc of termina, read at the revision 5f6baa8 that the workspace pins, holds it up to ESC `\\` or BEL and then drops it.
- plan-edges: The cut at 199 characters can fall inside a flag of England, Scotland or Wales and leave tag characters, which hidden_in counts as hidden. Not covered lists a cut inside a joined character, so this is no finding. The generator of the_text_is_safe_for_any_line will meet it if the test also asserts that no hidden character stays.
- plan-edges: The MODIFIED requirements were compared with the main specs by a diff. No scenario and no check is dropped.
- plan-edges: No planned test is out of scope, and no enforcement script exists, so none was run.
- plan-fit: D4 marks a line as seen by a read position of the same journal. sight.rs already holds that rule (Person::read and the journal check in record and cover), and the Reuse row names sight.rs. The implementation should call it and not write it again in state/notify.rs.
- plan-fit: The other rows of `## Reuse` name the closest pattern: pictures.rs, notices.rs, TimeDividersTable, kitty.rs with base64, probe.rs with late_replies.rs, and run_match. The change adds no dependency.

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
| openspec/changes/line-notify/design.md | 30fa98d3e8687c9086dc8a1317f0d64d56d83e49 |  |
| openspec/changes/line-notify/explore.md | a56efd38b83954bc1d854f02636e46d178a3d0d8 |  |
| openspec/changes/line-notify/proposal.md | e1944688239cb8a22a9939518ee0471e2ffa7e5d |  |
| openspec/changes/line-notify/specs/client-config/spec.md | 1e15f86edf83280d50ec8609a300d36f1c6b6b5c |  |
| openspec/changes/line-notify/specs/client-layout/spec.md | d925ea4592266183227b1f02f281da57a6f99ca1 |  |
| openspec/changes/line-notify/specs/client-notices/spec.md | c50c8acce9e5187cff9543ea0678cb79295d8c26 |  |
| openspec/changes/line-notify/specs/config-store/spec.md | 83fcbe0d78d993741f67b8a6ef6dc37c8fb14242 |  |
| openspec/changes/line-notify/specs/line-notifications/spec.md | c8605e146d26aeb88edbfbc6512ae77800fd6d0c |  |
| openspec/changes/line-notify/specs/line-rules/spec.md | 51d516626f186936cada60726f8c36887b701a93 |  |
| openspec/changes/line-notify/tasks.md | sha256:d1d9ce0799d0804beb55c825b59823bb6db615271620f976cfe822a5604afcd7 |  |
