---
verdict: approve
phase: plan
reviewed_at: 2026-12-20T21:49:09+00:00
head: 1a57b16185b24d6eb5c200f04364b2a688429046
round: 2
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

## Repeats

None.

## Accepted

| id | severity | disposition | reason | ticket |
|---|---|---|---|---|
| R-9 | suggestion | deferred | a proptest of no output, no mark over generated layouts is worth having but is not needed to fix the bug | https://github.com/seanb4t/mu-portal/issues/713 |

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | fcc6505c5729022379da75a788f7ac6938980779 | e85e95b617cf386b69a702f98fc4854da746625291805679ce694552af82940e | 228b228b7d4c | approve-with-notes | 10 | 0 | 0 | 0 |  |
| 2 | plan | check | 1a57b16185b24d6eb5c200f04364b2a688429046 | 9c7cffa09972ee27e41fae62be22bca354984b5ae5699f2f495ce18bc3c95cc8 | 4069288dc000 | approve | 0 | 0 | 0 | 0 |  |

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
| R-1 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D2: A pane must show the event in a stream that is neither quiet nor a stream of mu"],"The check uses the route of `crates/mu-model/src/state.rs`, so it follows each later rule of where a line goes."] | fixed | 1a57b16185b24d6eb5c200f04364b2a688429046 | 1 |  |  | D2 routes only the loud streams, but an output's omit vetoes the whole line on all its streams, so a line that no pane shows can still mark. |
| R-2 | 1 | 1 | should-fix | deviates-design | next-change | ["artifact",["design.md","D5: The terminal client keeps no rule of its own"],"because OpenSpec cannot drop the one scenario of a hidden echo from a modified requirement."] | refuted | openspec validate --strict refuses a MODIFIED requirement that drops a scenario name (MODIFIED omits scenario), and the old scenario A hidden echo gives a mark cannot stay, so the split is needed |  |  | scope? in-change 0.83 | D5 rejects a MODIFIED delta because OpenSpec cannot change one scenario of it, but this repo already changed scenarios of this very requirement under MODIFIED. |
| R-3 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D2: A pane must show the event in a stream that is neither quiet nor a stream of mu"],"`is_news` removes the quiet streams of the layout of the world and the streams of mu from the streams of the event, and asks `route` for the panes of the rest."] | fixed | 1a57b16185b24d6eb5c200f04364b2a688429046 | 1 |  |  | D2 drops the quiet streams before it asks route, but an output that omits one stream of a line shows none of it. A line in main and a quiet omitted stream (such as chan-ooc) shows in no pane, yet is_news finds main and marks, so I2 fails, and no task tests an omit. |
| R-4 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"I1: A world with the focus never gets the mark. Enforced: `crates/mu-model/src/state/session.rs`. Test: `an_unseen_world` in `crates/mu-model/tests/snapshot.rs`."] | fixed | 1a57b16185b24d6eb5c200f04364b2a688429046 | 1 |  |  | The test named for I1 gives its one line to beta/bryn, not to the world with the focus, so it passes with the focus check of mark_unseen removed. No planned test gives news or a lost connection to the world with the focus, and D3 adds a new path that marks. |
| R-5 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/client-model/spec.md","Requirement: A lost connection gives the unseen mark"],"the core SHALL mark that world as unseen, whatever the layout shows."] | fixed | 1a57b16185b24d6eb5c200f04364b2a688429046 | 1 |  |  | The requirement marks a lost connection whatever the layout shows, but task 1.3 plans a_lost_connection_marks with no layout, so the system line shows in main. A rule that put the disconnect through the pane check of is_news would still pass it. |
| R-6 | 1 | 1 | suggestion | in-change |  | ["path","crates/mu-config/src/stream.rs",155] | fixed | 1a57b16185b24d6eb5c200f04364b2a688429046 | 1 |  | severity? should-fix 0.71 | The panes show an event in Streams::from_wire of its streams, which gives main for an empty, too long or bad list. D2 starts from the streams of the event, so a list with a bad name can show in main and give no mark. No scenario and no line of Not covered names it. |
| R-7 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D1: The kind and the source of an event decide if it can be news"],"It accepts a line from the game, a prompt from the game with text, a custom event, and an echo event from a script."] | fixed | 1a57b16185b24d6eb5c200f04364b2a688429046 | 1 |  | severity? should-fix 0.75 | A prompt whose text is only escape codes or spaces shows an empty unfinished line, but D1 does not say if it is a prompt with text. A check on the raw text marks it, and no scenario or line of Not covered decides it. |
| R-8 | 1 | 1 | suggestion | in-change |  | ["path","crates/mu-core/src/event.rs",157] | fixed | 1a57b16185b24d6eb5c200f04364b2a688429046 | 1 |  | severity? should-fix 0.78 | An input of a script (kind input, source script) is no echo for on_event, so it shows in main as a game line. It marks today, and D1 drops its mark, but no scenario and no line of Not covered names it. |
| R-9 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Goals / Non-Goals"],"The rule reads the same route as the lines of the panes, so a mark never comes for a line that no pane shows."] | deferred | ticket: https://github.com/seanb4t/mu-portal/issues/713; reason: a proptest of no output, no mark over generated layouts is worth having but is not needed to fix the bug |  |  |  | The rule that a mark never comes for a line that no pane shows ranges over every layout (show, omit, quiet, all_worlds) and every stream list, an unbounded domain that the example tests sample at a few points, and ped-1 shows a point they miss. |
| R-10 | 1 | 1 | should-fix | in-change | next-change | ["artifact",["review","intent"],"Keys move the focus between worlds"] | fixed | 1a57b16185b24d6eb5c200f04364b2a688429046 | 1 |  |  | the requirement 'Keys move the focus between worlds' carries no item of the proposal's What Changes and no part of the goal |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/activity-mark/.openspec.yaml | 211f73ac57112b78df283b56626a80bc44853b15 |  |
| openspec/changes/activity-mark/clarify.md | 36bcb2a069bfa41484ea40d1fa9dce55bf5c3478 |  |
| openspec/changes/activity-mark/design.md | c3824c31a7ecd20dc15a3c06a5a385f853862488 |  |
| openspec/changes/activity-mark/explore.md | 78aaf58b42598609c0fd8d40761b1c2ba606317c |  |
| openspec/changes/activity-mark/proposal.md | b44e71723bcfd17e8e4b96ec2a049cf2826cb77b |  |
| openspec/changes/activity-mark/specs/client-model/spec.md | 4e8d8dc8a769d2ea9127bd6cfe3d86c20f71bb4b |  |
| openspec/changes/activity-mark/specs/terminal-client/spec.md | 942a57eca95712499a86a6845bef33f128b7db30 |  |
| openspec/changes/activity-mark/tasks.md | sha256:02005774fbd0f80a932982d2714c9d3ab9572da2d311b49322a6209de689e375 |  |
