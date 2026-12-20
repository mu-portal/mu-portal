---
verdict: approve-with-notes
phase: plan
reviewed_at: 2026-12-20T17:56:26+00:00
head: fcc6505c5729022379da75a788f7ac6938980779
round: 1
next_id: 11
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
| a world gets the mark only for a line that a pane of its layout shows, in a stream that is not quiet | goal | A shown line gives the unseen mark; Other events give no unseen mark; The tab of a world marks unseen news |
| A line that shows in a pane still marks. | goal | A shown line gives the unseen mark |
| does a prompt with text count as news? | goal | A shown line gives the unseen mark |
| A disconnect? | goal | A lost connection gives the unseen mark |
| A returned send? | goal | A returned send gives the unseen mark |
| The core gives a world without the focus the unseen mark only for news. News is a line of the game, a prompt with text, a custom event of a script or an echo event of a script, when a pane of the layout of its world shows it in a stream that is neither quiet nor a stream of mu. | what-changes | A shown line gives the unseen mark; The tab of a world marks unseen news |
| A disconnect that ends a live connection marks. A disconnect of a world that was not connected, such as a failed attempt to reconnect, does not mark. | what-changes | A lost connection gives the unseen mark |
| A returned send marks its world, as today. | what-changes | A returned send gives the unseen mark |
| These events no longer mark: a connect, a login, a message, a script error, an empty prompt, the echo of a send, and a line that no pane shows. | what-changes | Other events give no unseen mark; A shown line gives the unseen mark; The tab of a world marks unseen news |
| **BREAKING**: a quiet stream now also stops the mark. An output that shows a quiet stream still shows its lines, but those lines give no mark. | what-changes | A shown line gives the unseen mark |
| **BREAKING**: the echo of a send gives no mark, also with `echo = "hide"` and also for a send from another client. Today a hidden echo marks. | what-changes | Other events give no unseen mark; The tab of a world marks unseen news |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-1 | plan-approach | should-fix | in-change | D2 routes only the loud streams, but an output's omit vetoes the whole line on all its streams, so a line that no pane shows can still mark. | design.md > D2: A pane must show the event in a stream that is neither quiet nor a stream of mu — "The check uses the route of `crates/mu-model/src/state.rs`, so it follows each later rule of where a line goes." | In D2, count a pane only if it is in the route of all the streams of the event (the panes that show the line) and in the route of its loud streams; add a scenario of a line in `main` and a quiet `chat` that an output omits. |  |  | wrong-behaviour |
| R-2 | plan-approach | should-fix | deviates-design | D5 rejects a MODIFIED delta because OpenSpec cannot change one scenario of it, but this repo already changed scenarios of this very requirement under MODIFIED. | design.md > D5: The terminal client keeps no rule of its own — "because OpenSpec cannot drop the one scenario of a hidden echo from a modified requirement."; scope basis: design.md > D5: The terminal client keeps no rule of its own — "The requirement "Keys move the focus" of terminal-client splits into two requirements" | Write terminal-client as one MODIFIED "Keys move the focus" block with the new mark text and the hidden-echo scenario turned to no mark; drop the REMOVED and the two ADDED requirements, and fix the reason in D5. |  | scope? in-change 0.83 | next-change |
| R-10 | plan-approach | should-fix | in-change | the requirement 'Keys move the focus between worlds' carries no item of the proposal's What Changes and no part of the goal | review > intent — "Keys move the focus between worlds" | add the item to proposal.md, or drop the requirement |  |  | next-change |
| R-3 | plan-edges | should-fix | in-change | D2 drops the quiet streams before it asks route, but an output that omits one stream of a line shows none of it. A line in main and a quiet omitted stream (such as chan-ooc) shows in no pane, yet is_news finds main and marks, so I2 fails, and no task tests an omit. | design.md > D2: A pane must show the event in a stream that is neither quiet nor a stream of mu — "`is_news` removes the quiet streams of the layout of the world and the streams of mu from the streams of the event, and " | Change D2: route the full stream list of the event, and count a returned pane only if its table takes one stream that is neither quiet nor of mu (the panes of route(full) that are also in route(loud)). Add to task 1.1 the test `a_line_that_an_omit_hides_does_not_mark` in crates/mu-model/tests/unseen.rs: output main shows main and chat, omits chat, the layout makes chat quiet, a line of beta/bryn in main and chat gives no mark. |  |  | wrong-behaviour |
| R-4 | plan-edges | should-fix | in-change | The test named for I1 gives its one line to beta/bryn, not to the world with the focus, so it passes with the focus check of mark_unseen removed. No planned test gives news or a lost connection to the world with the focus, and D3 adds a new path that marks. | design.md > Invariants — "I1: A world with the focus never gets the mark. Enforced: `crates/mu-model/src/state/session.rs`. Test: `an_unseen_world" | Add to task 1.3 the tests `a_line_of_the_world_with_the_focus_does_not_mark` and `a_lost_connection_of_the_world_with_the_focus_does_not_mark` in crates/mu-model/tests/unseen.rs: connect alpha/aria, give it a game line in main and then a disconnect, and assert that the snapshot holds no mark for alpha/aria. Name them as the test of I1. |  |  | false-test |
| R-5 | plan-edges | should-fix | in-change | The requirement marks a lost connection whatever the layout shows, but task 1.3 plans a_lost_connection_marks with no layout, so the system line shows in main. A rule that put the disconnect through the pane check of is_news would still pass it. | specs/client-model/spec.md > Requirement: A lost connection gives the unseen mark — "the core SHALL mark that world as unseen, whatever the layout shows." | Add to task 1.3 the test `a_lost_connection_that_no_pane_shows_marks` in crates/mu-model/tests/unseen.rs: a layout whose output main shows only chat (or that makes main quiet), beta/bryn connects, a disconnect comes, and the snapshot marks beta/bryn. |  |  | false-test |
| R-6 | plan-edges | suggestion | in-change | The panes show an event in Streams::from_wire of its streams, which gives main for an empty, too long or bad list. D2 starts from the streams of the event, so a list with a bad name can show in main and give no mark. No scenario and no line of Not covered names it. | crates/mu-config/src/stream.rs:155 — "/// The streams of an event as the wire gives them. A list that is empty, too long, or holds a" | Say in D2 that is_news starts from the same Streams value that on_event routes (Streams::from_wire of the event), and add `a_line_with_a_bad_stream_name_marks` to task 1.1 in crates/mu-model/tests/unseen.rs, with the layout default and the stream list ["Bad Name"]. |  | severity? should-fix 0.71 |  |
| R-7 | plan-edges | suggestion | in-change | A prompt whose text is only escape codes or spaces shows an empty unfinished line, but D1 does not say if it is a prompt with text. A check on the raw text marks it, and no scenario or line of Not covered decides it. | design.md > D1: The kind and the source of an event decide if it can be news — "It accepts a line from the game, a prompt from the game with text, a custom event, and an echo event from a script." | Say in D1 whether the text of a prompt is the raw text or the converted text, and add `a_prompt_of_only_a_color_code_does_not_mark` (or `..._marks`) to task 1.1 in crates/mu-model/tests/unseen.rs, or list the case under Not covered. |  | severity? should-fix 0.75 |  |
| R-8 | plan-edges | suggestion | in-change | An input of a script (kind input, source script) is no echo for on_event, so it shows in main as a game line. It marks today, and D1 drops its mark, but no scenario and no line of Not covered names it. | crates/mu-core/src/event.rs:157 — "Origin::Script => Self::Script," | Name the input of a script in the requirement "Other events give no unseen mark" with a scenario, and add `the_send_of_a_script_does_not_mark` to task 1.2 in crates/mu-model/tests/unseen.rs, or list the case under Not covered. |  | severity? should-fix 0.78 |  |
| R-9 | plan-edges | suggestion | in-change | The rule that a mark never comes for a line that no pane shows ranges over every layout (show, omit, quiet, all_worlds) and every stream list, an unbounded domain that the example tests sample at a few points, and ped-1 shows a point they miss. | design.md > Goals / Non-Goals — "The rule reads the same route as the lines of the panes, so a mark never comes for a line that no pane shows." | Add a proptest (the proptest crate, as in crates/mu-model/tests/changes.rs) to crates/mu-model/tests/unseen.rs: for generated output tables and quiet patterns over a few stream names, and a game line of beta/bryn in a generated stream list, the mark is set only if a pane of beta/bryn got the line and the pane takes a stream that is not quiet. |  |  |  |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | fcc6505c5729022379da75a788f7ac6938980779 | e85e95b617cf386b69a702f98fc4854da746625291805679ce694552af82940e | 228b228b7d4c | approve-with-notes | 10 | 0 | 0 | 0 |  |

## Judge

judge: 18 questions, 0.001 USD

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

- plan-approach: The active change command-names (0 of 37 tasks done) renames "Keys move the focus" to "Keys change the current world" and keeps its scenario "A hidden echo gives a mark". The REMOVED requirement of this change makes the archive of whichever change goes second fail, and neither proposal.md nor design.md names the overlap. This is likely a question for plan-fit.
- plan-approach: Design Context states the server records a custom event in the stream main, and `Command::Emit` in crates/mu-core/src/session.rs records it with `record`, which uses `Streams::main()`. The scenario "A custom event that no pane shows" has a script record a custom event in the stream chat, which the server cannot produce today; a model test can still feed it.
- plan-approach: The working tree holds uncommitted edits of crates/mu-model/src/server.rs (an `is_news` method already in place). Repository facts were read from the files at hand; the cited lines of mu-config, mu-core and the archive are not among the edited files.
- plan-approach: The requirement "Keys move the focus between worlds" restates the key part of the old requirement and carries no part of the ask, so no intent entry names it.
- plan-edges: I1: A world with the focus never gets the mark \| enforced at Session::mark_unseen, crates/mu-model/src/state/session.rs:455 \| boundary test none: an_unseen_world gives no event to the world with the focus (ped-2)
- plan-edges: I2: An event that no pane shows in a stream that is not quiet gives no mark, except a lost connection and a returned send \| enforced at is_news, planned in crates/mu-model/src/server.rs \| boundary test a_line_that_no_pane_shows_does_not_mark and a_shown_line_of_a_quiet_stream_does_not_mark; the omit edge has none and D2 lets it through (ped-1)
- plan-edges: I3: An echo of a send never marks, whatever the layout and the setting echo \| enforced at is_news by kind and source, planned \| boundary test the_echo_of_a_send_that_a_pane_shows_does_not_mark and a_hidden_echo_gives_no_mark
- plan-edges: I4: A pane of all worlds never counts for a prompt \| enforced at is_news, planned \| boundary test a_prompt_that_only_a_pane_of_all_worlds_shows_does_not_mark
- plan-edges: I5: An empty prompt never marks \| enforced at is_news, planned \| boundary test an_empty_prompt_does_not_mark
- plan-edges: I6: A disconnect marks exactly when the state before it is Connected, whatever the layout \| enforced at on_event before World::note, planned \| boundary test a_lost_connection_marks (Connected), a_failed_attempt_to_reconnect_does_not_mark (Disconnected), a_disconnect_of_a_world_that_was_not_connected_does_not_mark; the layout edge has none (ped-3)
- plan-edges: I7: A kind outside the list of D1 never marks \| enforced at is_news, planned \| boundary test the seven tests of task 1.2
- plan-edges: I8: A returned send marks its world unless it has the focus \| enforced at give_back, crates/mu-model/src/texts.rs:196 \| boundary test a_returned_send_marks
- plan-edges: No enforcement point exists as a script: each one is Rust code in mu-model or mu-config, so no probe ran.
- plan-edges: The plan was read at head. The working tree holds uncommitted edits of crates/mu-model/src/server.rs, crates/mu-model/tests/support/mod.rs and a new crates/mu-model/tests/unseen.rs; this review did not judge them.
- plan-edges: Each test that tasks 2.1 and 2.2 name exists at head in crates/mu-tui/tests/app.rs, and the filter of task 2.2 selects the seven tests of the keys.
- plan-edges: The existing tests that expect a mark (two_worlds, the snapshots of mu-tui and the e2e tests of crates/mu-cli/tests/client.rs) get it from a game line in main, which stays news.
- plan-fit: Reuse rows hold: is_news calls State::route, Layout::is_quiet, is_game and StreamName::is_internal, which exist in the working tree. The design rejects a second walk over the outputs.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D2: A pane must show the event in a stream that is neither quiet nor a stream of mu"],"The check uses the route of `crates/mu-model/src/state.rs`, so it follows each later rule of where a line goes."] |  |  |  |  |  | D2 routes only the loud streams, but an output's omit vetoes the whole line on all its streams, so a line that no pane shows can still mark. |
| R-2 | 1 | 1 | should-fix | deviates-design | next-change | ["artifact",["design.md","D5: The terminal client keeps no rule of its own"],"because OpenSpec cannot drop the one scenario of a hidden echo from a modified requirement."] |  |  |  |  | scope? in-change 0.83 | D5 rejects a MODIFIED delta because OpenSpec cannot change one scenario of it, but this repo already changed scenarios of this very requirement under MODIFIED. |
| R-3 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D2: A pane must show the event in a stream that is neither quiet nor a stream of mu"],"`is_news` removes the quiet streams of the layout of the world and the streams of mu from the streams of the event, and asks `route` for the panes of the rest."] |  |  |  |  |  | D2 drops the quiet streams before it asks route, but an output that omits one stream of a line shows none of it. A line in main and a quiet omitted stream (such as chan-ooc) shows in no pane, yet is_news finds main and marks, so I2 fails, and no task tests an omit. |
| R-4 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"I1: A world with the focus never gets the mark. Enforced: `crates/mu-model/src/state/session.rs`. Test: `an_unseen_world` in `crates/mu-model/tests/snapshot.rs`."] |  |  |  |  |  | The test named for I1 gives its one line to beta/bryn, not to the world with the focus, so it passes with the focus check of mark_unseen removed. No planned test gives news or a lost connection to the world with the focus, and D3 adds a new path that marks. |
| R-5 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/client-model/spec.md","Requirement: A lost connection gives the unseen mark"],"the core SHALL mark that world as unseen, whatever the layout shows."] |  |  |  |  |  | The requirement marks a lost connection whatever the layout shows, but task 1.3 plans a_lost_connection_marks with no layout, so the system line shows in main. A rule that put the disconnect through the pane check of is_news would still pass it. |
| R-6 | 1 | 1 | suggestion | in-change |  | ["path","crates/mu-config/src/stream.rs",155] |  |  |  |  | severity? should-fix 0.71 | The panes show an event in Streams::from_wire of its streams, which gives main for an empty, too long or bad list. D2 starts from the streams of the event, so a list with a bad name can show in main and give no mark. No scenario and no line of Not covered names it. |
| R-7 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D1: The kind and the source of an event decide if it can be news"],"It accepts a line from the game, a prompt from the game with text, a custom event, and an echo event from a script."] |  |  |  |  | severity? should-fix 0.75 | A prompt whose text is only escape codes or spaces shows an empty unfinished line, but D1 does not say if it is a prompt with text. A check on the raw text marks it, and no scenario or line of Not covered decides it. |
| R-8 | 1 | 1 | suggestion | in-change |  | ["path","crates/mu-core/src/event.rs",157] |  |  |  |  | severity? should-fix 0.78 | An input of a script (kind input, source script) is no echo for on_event, so it shows in main as a game line. It marks today, and D1 drops its mark, but no scenario and no line of Not covered names it. |
| R-9 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Goals / Non-Goals"],"The rule reads the same route as the lines of the panes, so a mark never comes for a line that no pane shows."] |  |  |  |  |  | The rule that a mark never comes for a line that no pane shows ranges over every layout (show, omit, quiet, all_worlds) and every stream list, an unbounded domain that the example tests sample at a few points, and ped-1 shows a point they miss. |
| R-10 | 1 | 1 | should-fix | in-change | next-change | ["artifact",["review","intent"],"Keys move the focus between worlds"] |  |  |  |  |  | the requirement 'Keys move the focus between worlds' carries no item of the proposal's What Changes and no part of the goal |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/activity-mark/.openspec.yaml | 211f73ac57112b78df283b56626a80bc44853b15 |  |
| openspec/changes/activity-mark/clarify.md | 36bcb2a069bfa41484ea40d1fa9dce55bf5c3478 |  |
| openspec/changes/activity-mark/design.md | 699852d5ca6125e29c96ddfcb54116d1b6040143 |  |
| openspec/changes/activity-mark/explore.md | 8453e392711f966ad5e172fd2a2119e03ed41c69 |  |
| openspec/changes/activity-mark/proposal.md | c2c39d413169759c001a39dfdb0c99607bed0723 |  |
| openspec/changes/activity-mark/specs/client-model/spec.md | c33d3830cbfb7bee16afc1bf5d0e54239eb10814 |  |
| openspec/changes/activity-mark/specs/terminal-client/spec.md | 86245de3a0dd8a706a0fee02a0385cedbd529d25 |  |
| openspec/changes/activity-mark/tasks.md | sha256:ac0e0157575e45585c5f8292172602c1d55965f20ade928a987022b7f38db88c |  |
