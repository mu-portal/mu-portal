---
verdict: approve
phase: plan
reviewed_at: 2026-12-19T12:22:53+00:00
head: 4ea735d20b5d89ca440ed285319fface11a07962
round: 2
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
| Client: move the pane keys for the focus between worlds off Ctrl+N and Ctrl+P. | goal | Keys move the focus; The keys table binds a key to an entry; The keys of an entry come from the keymaps in use; The keys of an entry show its key sequences; The default sequences of the panes |
| **BREAKING** for the user of the client: Ctrl+N and Ctrl+P no longer move the focus between worlds. | what-changes | Keys move the focus; The keys table binds a key to an entry |
| `focus-prev` gets the default keys Alt+Left and Alt+Up, and `focus-next` gets Alt+Right and Alt+Down. TinyFugue uses Esc+Left and Esc+Right for the previous and the next world, and WeeChat uses Alt+Left, Alt+Right, Alt+Up and Alt+Down for the previous and the next buffer. Esc then an arrow is the code that a terminal sends for Alt and that arrow. | what-changes | Keys move the focus; Each world keeps its own scroll position; Alt+Enter sends each line as a command; The sends to a world go in order; A refusal changes only its world; The client takes back the texts that wait when the stream ends; Each world keeps an input history; Each world keeps its own editor; The keys of an entry come from the keymaps in use; The keys of an entry show its key sequences; The default sequences of the panes; The keys table binds a key to an entry; The blocks of the screen; A layout can hold several editors |
| In the panes, Ctrl+P gets the entry `history-prev` and Ctrl+N gets `history-next`, the entries of Up and Down. That is their readline meaning: they move the cursor one line, and on the first or the last line they walk the history. | what-changes | Ctrl+P and Ctrl+N act as Up and Down |
| The sequences `leader f n` and `leader f p` stay. | what-changes | The default sequences of the panes; The keys of an entry show its key sequences |
| The client guide and the first-run guide list the new keys. The note on terminals says that a macOS terminal can send Option+Left and Option+Right as word moves, and names Alt+Up, Alt+Down and the leader sequences as the keys that still work. | what-changes | task 3.1 |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

## Repeats

None.

## Accepted

| id | severity | disposition | reason | ticket |
|---|---|---|---|---|
| R-10 | suggestion | deferred | No test runs a real terminal; the owner checks Alt+Up and Alt+Down by hand in Ghostty on macOS | https://github.com/seanb4t/mu-portal/issues/669 |

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 03f6a621e73863a515383274049684d28f852c12 | 99d80ce6665fde5658cdfabc0e7fcccf666e040ce1cd75ac27bbc5735ddfec78 | 0d36f28c5dd3 | changes-requested | 12 | 0 | 0 | 0 |  |
| 2 | plan | check | 4ea735d20b5d89ca440ed285319fface11a07962 | 83c2e5efff1c16c29724b11b72b128509e395be5b50a1a6923f335b5be4d0938 | 4c3e834ff72d | approve | 0 | 0 | 0 | 0 |  |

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
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",[".openspec.yaml","goal"],"Client: move the pane keys for the focus between worlds off Ctrl+N and Ctrl+P."] | fixed | b4824d7bad3e300a39cd3c89db6572e86c806be1 | 1 |  |  | The main spec client-commands keeps Ctrl+N as the key that moves the focus in two scenarios, and no delta of the change modifies them. After the archive, the spec contradicts the goal and the change's own scenario, and task 2.2 moves their pty test to Alt+Right, away from its scenario. |
| R-2 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"The help lists `focus-next` as `alt+right, alt+down, ctrl+g f n`."] | fixed | b4824d7bad3e300a39cd3c89db6572e86c806be1 | 1 |  |  | The main spec client-theme has the scenario 'A heading and a key', whose THEN needs `ctrl+n` in the row of `focus-next`. The change removes that key from the row, and no delta modifies the scenario, so it is false after the archive. |
| R-3 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["proposal.md","What Changes"],"Esc then an arrow is the code that a terminal sends for Alt and that arrow."] | fixed | b4824d7bad3e300a39cd3c89db6572e86c806be1 | 1 |  |  | The proposal says that Esc then an arrow is the code of Alt and that arrow, so the TinyFugue Esc+Left is the new key. At head, termina reads Esc Esc as Escape alone, so Esc before a legacy arrow code (`\\x1b\\x1b[D`) gives alert-dismiss and the text `[D` in the editor. Only `CSI 1;3D` reaches the new binding. |
| R-4 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/terminal-client/spec.md","Scenario: Ctrl+N and Ctrl+P keep the focus"],"**WHEN** the user presses Ctrl+N and then Ctrl+P"] | fixed | b4824d7bad3e300a39cd3c89db6572e86c806be1 | 1 |  |  | The scenario Ctrl+N and Ctrl+P keep the focus checks the top row only after both keys. With two worlds the old bindings move next and then back, so the planned test passes with Ctrl+N and Ctrl+P still bound to the focus entries. |
| R-5 | 1 | 1 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/app.rs",833] | fixed | b4824d7bad3e300a39cd3c89db6572e86c806be1 | 1 |  |  | back_to_a_scrolled_world, the test of Back to a scrolled world, still passes unchanged after the change: Ctrl+N and Ctrl+P then walk an empty history, the focus never moves, and the pane rows stay equal. Task 2.1 finds the presses to change only by failing tests. |
| R-6 | 1 | 1 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/app.rs",1055] | fixed | b4824d7bad3e300a39cd3c89db6572e86c806be1 | 1 |  |  | focus_moves_between_two_lines, the test of The focus moves between two lines, passes unchanged after the change: Ctrl+N becomes history-next on an empty editor, and the send of two still goes to alpha/aria with no focus move at all. |
| R-7 | 1 | 1 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/app.rs",2340] | fixed | b4824d7bad3e300a39cd3c89db6572e86c806be1 | 1 |  |  | a_walk_stays_with_its_world passes unchanged after the change: Ctrl+N ends the walk to draft and Ctrl+P walks back to one, so both assertions hold with no focus move. |
| R-8 | 1 | 1 | should-fix | in-change | false-test | ["path","crates/mu-cli/tests/client.rs",4368] | fixed | b4824d7bad3e300a39cd3c89db6572e86c806be1 | 1 |  |  | a_removed_key_does_not_show binds ctrl+n to none and asserts the row has no ctrl+n. After the change that holds whatever alt+right does, and task 2.2 only changes tests that expect ctrl+n, not one that expects its absence. |
| R-9 | 1 | 1 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/app.rs",935] | fixed | b4824d7bad3e300a39cd3c89db6572e86c806be1 | 1 |  |  | The property test focus_is_always_valid presses ctrl n and ctrl p for its Next and Previous steps. After the change those run the history entries, the focus never moves by key, and the property passes without testing the wrap of either direction. |
| R-10 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Risks / Trade-offs"],"\\u2192 Alt+Up and Alt+Down, and the leader sequences, still work. The guide says so."] | deferred | ticket: https://github.com/seanb4t/mu-portal/issues/669; reason: No test runs a real terminal; the owner checks Alt+Up and Alt+Down by hand in Ghostty on macOS |  |  | severity? should-fix 0.68 | The mitigation of the Ghostty and Terminal.app risk depends on Alt+Up and Alt+Down reaching mu on macOS. The exploration accepted that on the condition of a check by hand in Ghostty, but no task does that check, and the proposal calls the keys untested. |
| R-11 | 1 | 1 | suggestion | in-change |  | ["dependency",["termina@0.4.0","src/parse.rs"],191] | fixed | b4824d7bad3e300a39cd3c89db6572e86c806be1 | 1 |  | severity? should-fix 0.78 | A terminal that sends Alt+Left as Esc followed by the arrow code in one write (ESC ESC [ D) reaches mu as Escape, then the typed text [D: termina reads ESC ESC as Escape and restarts at the next byte. The proposal says Esc then an arrow is the Alt code, and Not covered lists only the slow two-press case. |
| R-12 | 1 | 1 | suggestion | in-change |  | ["artifact",["proposal.md","What Changes"],"Ctrl+Alt+Left and Ctrl+Alt+Right keep their meaning in the editor: the start and the end of the line."] | fixed | b4824d7bad3e300a39cd3c89db6572e86c806be1 | 1 |  |  | The proposal says Ctrl+Alt+Left and Ctrl+Alt+Right keep their editor meaning, but no scenario or planned test presses a focus key with an extra modifier. Keymap::get falls back to the plain arrow, which has no entry, so it holds today with no test to keep it. |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/pane-focus-keys/.openspec.yaml | befbe6bd3ef9fb31e05d9c0d1877d0068ce344b8 |  |
| openspec/changes/pane-focus-keys/clarify.md | 8e921793b4a09b967a8c2f5778bef0900c3d15bf |  |
| openspec/changes/pane-focus-keys/design.md | fbca3ba2a73c587cccb9bbdde573d0d6eaf74787 |  |
| openspec/changes/pane-focus-keys/explore.md | 8ae612d5707e181abd6c4619cf240ea7de894d02 |  |
| openspec/changes/pane-focus-keys/proposal.md | ee73ad0e83128d953f227bccd728739f12d65330 |  |
| openspec/changes/pane-focus-keys/specs/client-commands/spec.md | ed27b4b857a191c1a7ed13f4919b27e867622a8f |  |
| openspec/changes/pane-focus-keys/specs/client-config/spec.md | a0b55705374460ab6498e5eb53320645616d4572 |  |
| openspec/changes/pane-focus-keys/specs/client-layout/spec.md | 64f184485355ff6c0b80e81edfaac8191b4a20c0 |  |
| openspec/changes/pane-focus-keys/specs/client-theme/spec.md | dfdfba168ffcceb874433b53179f350ca9cd7269 |  |
| openspec/changes/pane-focus-keys/specs/entry-view/spec.md | ac324274356e872ce5e9befac1ba7208e8fd42c7 |  |
| openspec/changes/pane-focus-keys/specs/key-sequences/spec.md | 8f1c5a21328000b29fbe1b7edbdd344a8d061e89 |  |
| openspec/changes/pane-focus-keys/specs/terminal-client/spec.md | 58c5ae4e05951c4eb98fedc0c792eb08d199f76f |  |
| openspec/changes/pane-focus-keys/tasks.md | sha256:4f0b9c2eb26758a9115220831d0cac0862bff42f0ec797139d05b29736671639 |  |
