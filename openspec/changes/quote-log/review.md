---
verdict: approve
phase: plan
reviewed_at: 2026-12-19T02:22:51+00:00
head: 2b787630749defce29ee5395e9ca8862d4509720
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

None.

## Intent

| item | source | requirements |
|---|---|---|
| A player selects several past lines of a world | goal | The entry quote opens the search view on the IC lines; A key marks a line of the game; A key starts a range and keeps it; A change of the lines keeps an open range as marks; The marks stay until the view closes; The frame counts the marked lines; A quote holds at most 1000 marked lines; The IC lines show alone around a line; The marks have modal entries; A search can ask for the IC lines; A request can ask for only the IC lines |
| and sends them back to the game, so the player reposts the last part of a paused scene | goal | A key opens the review step; Enter in the review step sends the quote; A quote takes lines of the game of one world; A quote goes as a paced send; A paced send gives its texts in order with a wait; A quote group reaches the live TinyMUX game |
| The search view gets marks. The player marks lines of the game on the list and on the view of the lines around a line, one by one or as a range, and sends them back to the game through a review step. | what-changes | The entry quote opens the search view on the IC lines; A key marks a line of the game; A key starts a range and keeps it; A change of the lines keeps an open range as marks; The marks stay until the view closes; The frame counts the marked lines; A quote holds at most 1000 marked lines; A key opens the review step; The review step names what goes to the game; The review step edits the prefix; Enter in the review step sends the quote; The review step moves with the selection; Esc drops an open range and leaves the review step; The marks have modal entries; Esc goes back and then closes; A marked row of the search view has a style; The default sequences of the panes |
| The search gets a fourth kind of line, the IC lines: a line of the game with no stream other than `main`, which no exclude pattern of its world matches. The server applies the kind in `SearchLines`, so it also covers lines that are in the journal already. | what-changes | A request can ask for only the IC lines; The exclude patterns of a world drop its lines; A pattern that fails counts as no match; A request for IC lines names no sent line; The limits of a call count the lines that a pattern drops; A search can ask for the IC lines; The core reads the lines around a line; The top row of the frame names the scope and the kinds; A key cycles the kinds of line; Enter shows a line among the lines around it; The IC lines show alone around a line |
| The world configuration gets the table `quote` with `prefix`, `escape`, `max_bytes`, `wait_ms` and `exclude`. `ListWorlds` gives the first four to each client. | what-changes | The table quote sets how a world takes a quote; The escape table of a quote; The exclude patterns of a quote; A later layer replaces a field of quote; Built-in types set only quirks and line rules; ListWorlds gives the quote values of each world; A reload applies the quote values of a changed world; A fake world has the quote table of the global layer |
| The client core turns marked lines into sends: the text of each line with no color, each character of the escape table replaced, lines joined into groups under the size limit, and the prefix before each send. | what-changes | A quote takes lines of the game of one world; A quote is plain text; With no groups each line is one text; Lines join into groups under the size limit; A line that is longer than the limit goes alone; A group keeps an empty line only inside it; A quote has limits; A quote says its counts before it goes; A quote goes as a paced send |
| The client core gets the paced send: one text after the other, each after the answer of the one before it and a wait. It is a part of the one interface that each client uses, so the terminal client and the later Mac app share it. | what-changes | A paced send gives its texts in order with a wait; A paced send has limits; A world has one paced send at a time; A paced send needs a connected world; A text of a paced send is no command and no history; A typed text waits for the end of a paced send; A refusal ends a paced send; The end of the stream ends a paced send; The entry send-stop ends the paced send of the world in focus; A paced send that ends by itself gives no notice; A snapshot names each paced send; The top row counts the sends that wait; The top row shows a paced send; The default sequences of the panes |
| The built-in type `tinymux` gets values for a quote, and a live test sends a quote to the TinyMUX game of the repository. `pennmush` and `rhostmush` get those values from `tinymux`. A task reads the documentation of the two games first, and the plan changes if a fact differs. | what-changes | The quote values of the built-in types; Built-in types set only quirks and line rules; A quote group reaches the live TinyMUX game; A quote group of the size limit comes back whole |
| A guide page tells how to quote, and states the risk of a prefix that makes the game evaluate the text. | what-changes | task 5.5; task 1.6 |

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
| 1 | plan | pass | b16f14e53b12a69e9ae515bffe97ac3d66058919 | 7eb83028f9c5a36bf3ba5d6dd0885436b20e212ef43baba75f85e52ab7cccf5f | 5bb6800aa7a3 | approve-with-notes | 15 | 0 | 0 | 0 |  |
| 2 | plan | check | 2b787630749defce29ee5395e9ca8862d4509720 | fab5ad9acb2f893199e2d92b6a1ebf12c8702b744a5b747de0aea706b5b9bc81 | 1c6b36f1ad39 | approve | 0 | 0 | 0 | 0 |  |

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
| R-1 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D5: The paced send is a state of the core"],"When the stream ends, `Sends::lost` gives back each text that waited. The core drops the text of the paced send from that list"] | fixed | 2b787630749defce29ee5395e9ca8862d4509720 | 1 |  |  | pap-1: D5 says the paced text is in the list that Sends::lost gives at the end of the stream. But lost keeps the send that is with the server, so after D5 ends the paced send, the later refusal of that text goes into the editor.; ped-1: I6 breaks when the stream ends while a text of the paced send is with the server. Sends::lost keeps the released send, so the text that D5 drops from the lost list is never in that list. D5 ends the paced send at the end of the stream. The later refusal of that text then goes through on_answer and give_back, so the text returns to the editor. The planned scenario 'The server stops' has no text with the server, so no test reaches this case. |
| R-2 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","Reuse"],"The filter of the IC lines follows the kinds filter of `Journal::search` in `crates/mu-core/src/journal.rs` and `crates/mu-core/src/journal/file.rs`"] | fixed | 2b787630749defce29ee5395e9ca8862d4509720 | 1 |  |  | Reuse says the IC filter follows the kinds filter, which SearchRequest::takes applies after each examined row. D1 instead puts streams = 'main' into the SQL of FileJournal. There the LIMIT counts only the rows that pass, so the rows of pages and channels are read with no bound while the lock is held. |
| R-3 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["path","crates/mu-client/src/sends.rs",122] | fixed | 2b787630749defce29ee5395e9ca8862d4509720 | 1 |  | severity? blocker 0.68 | Core::send_paced does not refuse a world whose typed texts are still in Sends, so the first paced text can queue behind a typed text. If the server refuses that typed text, Sends gives back the refused text and each text queued behind it, the paced text included. on_answer sends those texts back to the client, which breaks I6. The paced send never gets an answer for its own id, so it never ends, and its kept typed texts never go, which breaks I7. D5 handles only an answer to the id of the paced text, and no task tests this order. |
| R-4 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["tasks.md","2. The IC lines"],"with `ic` and 32 exclude patterns that match no line, with a release build"] | fixed | 2b787630749defce29ee5395e9ca8862d4509720 | 1 |  |  | Task 2.3 checks that one call holds the journal lock for at most 100 ms, but it measures only patterns that match no line, which is the cheap middle of the range. The filter runs inside the journal read with no time limit. One match can run up to 1,000,000 backtracks, and a call can examine 20,000 rows with 32 patterns each, so the worst case is a pattern at the backtrack limit on every row. That case is not measured. |
| R-5 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/live-games/spec.md","Requirement: A quote group of the size limit comes back whole"],"send one text of a quote whose size is the `max_bytes` of the built-in type `tinymux`"] | fixed | 2b787630749defce29ee5395e9ca8862d4509720 | 1 |  |  | The requirement asks for a live group whose size is max_bytes, but the scenario only fills a group with 70-letter lines 'up to' the limit. Each line costs 70 letters plus 2 bytes of %r, so with the prefix of 6 bytes, 41 lines give 2956 bytes and 42 lines go over 3000. The group then stays about 44 bytes under the limit, and a game that cuts below 3000 bytes still passes. |
| R-6 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D3: The table `quote` and its way to the client"],"A client that gets no message, from a server of before this change, uses an empty prefix, no escape, `max_bytes` 0 and a wait of 1000 ms."] | fixed | 2b787630749defce29ee5395e9ca8862d4509720 | 1 |  |  | A configured `quote.wait_ms = 0` must reach the client as 0, but the default of a missing message is 1000. A convert in crates/mu-model/src/convert.rs that reads 0 as unset still passes every planned test. The tests of ListWorlds and of the plan use only the waits 500 and 1000, and 'No wait' calls send_paced directly. |
| R-7 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/world-config/spec.md","Requirement: The escape table of a quote"],"A value SHALL be a text of 1 to 8 characters with no control character."] | fixed | 2b787630749defce29ee5395e9ca8862d4509720 | 1 |  |  | The rule that an escape value holds no control character has no test. The scenario 'The edges of an entry' tests a control character only as a key, so a parse that skips the value check passes task 1.2. |
| R-8 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/search-view/spec.md","Requirement: A quote holds at most 1000 marked lines"],"IF a run of `search-mark`, a second `search-range` or `search-quote` gives more than 1000 marked lines, THEN it SHALL do nothing"] | fixed | 2b787630749defce29ee5395e9ca8862d4509720 | 1 |  |  | The 1000-line limit of the marks is tested only for search-mark. No test keeps a range, or runs search-quote with an open range, that would make more than 1000 marks. So the rules that the run then does nothing and that the range stays open are unproven. |
| R-9 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/line-search/spec.md","Requirement: The exclude patterns of a world drop its lines"],"It SHALL give the pattern only the first `match_kib` KiB of that text, as a line rule gets it."] | fixed | 2b787630749defce29ee5395e9ca8862d4509720 | 1 |  |  | No test checks the match_kib cut of the exclude patterns. Each planned line is short, so a filter that matches the whole text, or one that leaves out `cut`, passes task 2.2. |
| R-10 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"The lines of the texts of a quote, with the escape undone, are the given lines that are not blank, each one time"] | fixed | 2b787630749defce29ee5395e9ca8862d4509720 | 1 |  |  | I2 does not match the spec. It says that the texts hold only the given lines that are not blank, but the requirement keeps a blank line inside a group. A property test written from I2 then either fails on correct output or is loosened until it no longer checks where blank lines go. 'With the escape undone' also has more than one answer for an escape table that does not invert, such as `a` to `b`, and the planned generator does not exclude such tables. |
| R-11 | 1 | 1 | suggestion | in-change |  | ["artifact",["tasks.md","1. The quote values of a world"],"Let the schema of a built-in type in `crates/mu-core/src/world/builtin.rs` take `quote.prefix`, `quote.escape` and `quote.max_bytes`"] | fixed | 2b787630749defce29ee5395e9ca8862d4509720 | 1 |  | severity? should-fix 0.63 | The schema of a built-in type is the struct Quirks in layer.rs, not builtin.rs. Task 1.3 and Reuse send the author to the wrong file. |
| R-12 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D3: The table `quote` and its way to the client"],"`crates/mu-core/src/world/parse.rs`, `merge.rs` and `resolve.rs` get the table `quote` with its five fields"] | fixed | 2b787630749defce29ee5395e9ca8862d4509720 | 1 |  |  | D3 puts the table quote and its limits into parse.rs. But parse.rs holds only the generic parse. The fields of a layer are in LayerFile of layer.rs, and the limits are in check.rs. |
| R-13 | 1 | 1 | suggestion | in-change |  | ["artifact",["tasks.md","4. The rules of a quote"],"Read the quote values of each world from `ListWorlds` in `crates/mu-model/src/convert.rs`"] | fixed | 2b787630749defce29ee5395e9ca8862d4509720 | 1 |  |  | crates/mu-model/src/convert.rs converts the SGR codes of game text and reads no world of ListWorlds. Task 4.1 and Reuse name it as the place that reads the quote values. |
| R-14 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D5: The paced send is a state of the core"],"`send-stop` is a command of the core in `crates/mu-model/src/commands.rs`, in the group `Worlds`."] | fixed | 2b787630749defce29ee5395e9ca8862d4509720 | 1 |  | severity? blocker 0.75 | D5 puts send-stop into the group Worlds in commands.rs. But commands.rs has no groups. The group of a shared entry is set by shared() in the registry of mu-tui, and task 3.2 does not name that file. |
| R-15 | 1 | 1 | suggestion | in-change |  | ["path","crates/mu-client/src/sends.rs",386] | fixed | 2b787630749defce29ee5395e9ca8862d4509720 | 1 |  |  | I6 and I7 cover an unbounded set of orders: answers, refusals, typed texts, send-stop, the end of the stream and late waits. One example test for each way a send ends missed the orders of ped-1 and ped-2. Sends already has a proptest state machine of this kind. |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/quote-log/.openspec.yaml | d71bfb17f9bddde62d19532b9d7d9cbdd4155344 |  |
| openspec/changes/quote-log/clarify.md | 045d7534c7edb27780a70b79aa11aec22dee0339 |  |
| openspec/changes/quote-log/design.md | e8d12071366a165a38fc54dbe95187038b0a09a0 |  |
| openspec/changes/quote-log/explore.md | 248984bab2df3e6016509e97f59f348a3be47289 |  |
| openspec/changes/quote-log/proposal.md | 9780923f7a2de44cee5f9107e26905922b9f1230 |  |
| openspec/changes/quote-log/specs/client-model/spec.md | bef9b8448e27ecccf43831ac70600a6462f5f67c |  |
| openspec/changes/quote-log/specs/client-theme/spec.md | f8427ac826726f1cc3273a569855a2792bde9d4c |  |
| openspec/changes/quote-log/specs/key-sequences/spec.md | 3d6b151ac58d69fa3174c00433731603f9837a8a |  |
| openspec/changes/quote-log/specs/line-quote/spec.md | 35985ef3d4ab1cee018814a6b5a355d3ff7c45d1 |  |
| openspec/changes/quote-log/specs/line-search/spec.md | 8e8f4d36e23d24290c8670dc2272c05fc948268d |  |
| openspec/changes/quote-log/specs/live-games/spec.md | dcd9b7a571f5ec2ca6dfa329722a5ef49158345b |  |
| openspec/changes/quote-log/specs/paced-send/spec.md | aa92639ff2fe9c345d966ca0db61178d4630aaf5 |  |
| openspec/changes/quote-log/specs/search-view/spec.md | 89a6c00687775cc462bd62a86f326f9d79c06082 |  |
| openspec/changes/quote-log/specs/terminal-client/spec.md | 5639d1a139151729eea65bce31e305eab576958f |  |
| openspec/changes/quote-log/specs/world-config/spec.md | 03f64e999cc63df2a268283ccf026250a944586e |  |
| openspec/changes/quote-log/specs/world-sessions/spec.md | 64ad511fdd7b4cca985705635a918f105ab18e38 |  |
| openspec/changes/quote-log/tasks.md | sha256:8885342343747f0aea39b5dcf1ef1079eba860eb72ed4a00174e59a3639044b4 |  |
