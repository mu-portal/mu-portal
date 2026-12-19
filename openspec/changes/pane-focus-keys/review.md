---
verdict: changes-requested
phase: plan
reviewed_at: 2026-12-19T11:43:58+00:00
head: 03f6a621e73863a515383274049684d28f852c12
round: 1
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
| R-1 | plan-approach | blocker | in-change | The main spec client-commands keeps Ctrl+N as the key that moves the focus in two scenarios, and no delta of the change modifies them. After the archive, the spec contradicts the goal and the change's own scenario, and task 2.2 moves their pty test to Alt+Right, away from its scenario. | .openspec.yaml > goal — "Client: move the pane keys for the focus between worlds off Ctrl+N and Ctrl+P." | Add specs/client-commands/spec.md with a MODIFIED 'Each front end runs an entry the same way' that names Alt+Right in both scenarios, list client-commands under Modified Capabilities, and name the requirement in the Covers of task 2.2. |  |  | unmet-requirement |
| R-2 | plan-approach | blocker | in-change | The main spec client-theme has the scenario 'A heading and a key', whose THEN needs `ctrl+n` in the row of `focus-next`. The change removes that key from the row, and no delta modifies the scenario, so it is false after the archive. | proposal.md > What Changes — "The help lists `focus-next` as `alt+right, alt+down, ctrl+g f n`." | Add specs/client-theme/spec.md with a MODIFIED 'The built-in styles of the entry view parts' whose scenario names `alt+right` in the row of `focus-next`, and list client-theme under Modified Capabilities. |  |  | unmet-requirement |
| R-3 | plan-approach | should-fix | in-change | The proposal says that Esc then an arrow is the code of Alt and that arrow, so the TinyFugue Esc+Left is the new key. At head, termina reads Esc Esc as Escape alone, so Esc before a legacy arrow code (`\\x1b\\x1b[D`) gives alert-dismiss and the text `[D` in the editor. Only `CSI 1;3D` reaches the new binding. | proposal.md > What Changes — "Esc then an arrow is the code that a terminal sends for Alt and that arrow." | Replace the sentence in proposal.md with: mu reads Alt and an arrow from the code `CSI 1;3` and the arrow letter. Esc sent before an arrow's own code reads as Esc and then text. Keep the guide text of task 3.1 from saying that Esc+Left works. |  |  | wrong-behaviour |
| R-4 | plan-edges | should-fix | in-change | The scenario Ctrl+N and Ctrl+P keep the focus checks the top row only after both keys. With two worlds the old bindings move next and then back, so the planned test passes with Ctrl+N and Ctrl+P still bound to the focus entries. | specs/terminal-client/spec.md > Scenario: Ctrl+N and Ctrl+P keep the focus — "**WHEN** the user presses Ctrl+N and then Ctrl+P" | In the scenario and in `ctrl_n_and_ctrl_p_keep_the_focus` (task 2.1), assert `top(&mut app)` is `[alpha/aria] beta/bryn` after Ctrl+N alone, and again after Ctrl+P. |  |  | false-test |
| R-5 | plan-edges | should-fix | in-change | back_to_a_scrolled_world, the test of Back to a scrolled world, still passes unchanged after the change: Ctrl+N and Ctrl+P then walk an empty history, the focus never moves, and the pane rows stay equal. Task 2.1 finds the presses to change only by failing tests. | crates/mu-tui/tests/app.rs:833 — "press(&mut app, ctrl('n'));" | Name `back_to_a_scrolled_world` in task 2.1: press Alt+Right and Alt+Left, and assert `top(&mut app)` shows `[beta/bryn]` between the two presses. |  |  | false-test |
| R-6 | plan-edges | should-fix | in-change | focus_moves_between_two_lines, the test of The focus moves between two lines, passes unchanged after the change: Ctrl+N becomes history-next on an empty editor, and the send of two still goes to alpha/aria with no focus move at all. | crates/mu-tui/tests/app.rs:1055 — "press(&mut app, ctrl('n'));" | Name `focus_moves_between_two_lines` in task 2.1: press Alt+Right, and assert `app.focused()` is `Some("beta/bryn")` before the reply to `one`. |  |  | false-test |
| R-7 | plan-edges | should-fix | in-change | a_walk_stays_with_its_world passes unchanged after the change: Ctrl+N ends the walk to draft and Ctrl+P walks back to one, so both assertions hold with no focus move. | crates/mu-tui/tests/app.rs:2340 — "press(&mut app, ctrl('n'));" | Name `a_walk_stays_with_its_world` in task 2.1: press Alt+Right and Alt+Left, and assert `top(&mut app)` shows `[beta/bryn]` after Alt+Right. |  |  | false-test |
| R-8 | plan-edges | should-fix | in-change | a_removed_key_does_not_show binds ctrl+n to none and asserts the row has no ctrl+n. After the change that holds whatever alt+right does, and task 2.2 only changes tests that expect ctrl+n, not one that expects its absence. | crates/mu-cli/tests/client.rs:4368 — "assert!(!row.contains("ctrl+n"), "{row}");" | Name `a_removed_key_does_not_show` in task 2.2: the layer binds `"alt+right" = "none"`, and the test asserts that the row of `focus-next` holds no `alt+right` and still holds `alt+down`. |  |  | false-test |
| R-9 | plan-edges | should-fix | in-change | The property test focus_is_always_valid presses ctrl n and ctrl p for its Next and Previous steps. After the change those run the history entries, the focus never moves by key, and the property passes without testing the wrap of either direction. | crates/mu-tui/tests/app.rs:935 — "Step::Next => { press(&mut app, ctrl('n')); }" | Name `focus_is_always_valid` in task 2.1: its `Step::Next` and `Step::Previous` press Alt+Right and Alt+Left, and two more steps press Alt+Down and Alt+Up. In task 4.1 add `rg -n "ctrl\\('[np]'\\)\|x0e\|x10" crates/mu-tui/tests crates/mu-cli/tests` and check that each hit is a history or a layer test. |  |  | false-test |
| R-10 | plan-approach | suggestion | in-change | The mitigation of the Ghostty and Terminal.app risk depends on Alt+Up and Alt+Down reaching mu on macOS. The exploration accepted that on the condition of a check by hand in Ghostty, but no task does that check, and the proposal calls the keys untested. | design.md > Risks / Trade-offs — "→ Alt+Up and Alt+Down, and the leader sequences, still work. The guide says so." | Add a task step that presses Alt+Up and Alt+Down in Ghostty on macOS with its default setup, and records whether the focus moves, before task 3.1 writes the note on terminals. |  | severity? should-fix 0.68 |  |
| R-11 | plan-edges | suggestion | in-change | A terminal that sends Alt+Left as Esc followed by the arrow code in one write (ESC ESC [ D) reaches mu as Escape, then the typed text [D: termina reads ESC ESC as Escape and restarts at the next byte. The proposal says Esc then an arrow is the Alt code, and Not covered lists only the slow two-press case. | termina@0.4.0:src/parse.rs:191 — "b'\\x1B' => Ok(Some(Event::Key(KeyCode::Escape.into())))," | Add to `## Not covered` of design.md: a terminal that sends Alt and an arrow as Esc and the arrow code in one write gets Esc and typed text, as Alt+Home does today. State in the proposal that mu reads only the code `CSI 1;3` and the arrow letter as Alt and an arrow. |  | severity? should-fix 0.78 |  |
| R-12 | plan-edges | suggestion | in-change | The proposal says Ctrl+Alt+Left and Ctrl+Alt+Right keep their editor meaning, but no scenario or planned test presses a focus key with an extra modifier. Keymap::get falls back to the plain arrow, which has no entry, so it holds today with no test to keep it. | proposal.md > What Changes — "Ctrl+Alt+Left and Ctrl+Alt+Right keep their meaning in the editor: the start and the end of the line." | In task 2.1 add a test that presses Ctrl+Alt+Left and Ctrl+Alt+Right in `two_worlds()` and asserts that the top row stays `[alpha/aria] beta/bryn`. |  |  |  |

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

## Judge

judge: 24 questions, 0.001 USD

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

- plan-approach: The client-overlay scenario 'An entry of the panes does nothing' (openspec/specs/client-overlay/spec.md line 130) and the layout-editing scenario of the same name (openspec/specs/layout-editing/spec.md line 497) press Ctrl+N as the pane entry. After the change Ctrl+N runs no focus entry, so both still hold but no longer test that a focus key is kept out of the modal or arrange context. Alt+Right would keep their meaning.
- plan-approach: docs/src/content/docs/guides/client.md line 804 gives `ctrl+n, ctrl+g f n` as the example of a help row. Neither D4 nor task 3.1 names that line. Only the general check of task 4.1 would catch it.
- plan-approach: Checked and holding: D1 binding order gives the help row `alt+right, alt+down, ctrl+g f n` (Keymap::bind appends and keys_of keeps bind order); D2 history_prev and history_next move one line before they walk the history (crates/mu-tui/src/update.rs lines 1303-1330); D1 alternatives match ratatui-textarea at rev 462cce4 (Alt+N/P paragraph moves, Ctrl+Alt+Left/Right line head and end, no Alt-only arrow); D3 legacy `CSI 1;3C` parses as Right with Alt through the same path as Alt+Home.
- plan-edges: I1: The default keymap of the panes binds no focus entry to Ctrl+N or Ctrl+P \| enforced at Keymap::default, crates/mu-tui/src/keymap.rs:650 \| boundary test the_focus_keys_are_off_ctrl_n_and_ctrl_p (planned, task 1.1). It should name each key's entry, such as get(Alt+Up) == focus-prev.
- plan-edges: I2: The part Default keys of the client guide lists exactly the default keys \| enforced at the_guide_lists_every_default_key, crates/mu-tui/tests/keymap.rs:385 (set equality of pairs) \| boundary test the same test, existing.
- plan-edges: I3: The help lists focus-next as alt+right, alt+down, ctrl+g f n, in that order \| enforced at Keymap::keys_of, keymap.rs:377, in bind order \| boundary test help_has at crates/mu-tui/tests/app.rs:7770, which fails today and task 2.1 changes. That exact string also pins the direction of Alt+Down, which the two-world scenario The second pair cannot tell apart.
- plan-edges: I4: Ctrl+P and Ctrl+N run history-prev and history-next exactly, with NO_FALLBACK unchanged \| enforced at Keymap::default and NO_FALLBACK, keymap.rs:140 \| boundary tests ctrl_p_and_ctrl_n_walk_the_history (first line) and ctrl_p_inside_a_pose_moves_the_cursor (other line), planned in task 2.1. Both sides of the first-line check are planned.
- plan-edges: I5: A layer binding replaces the default of its key, so ctrl+n = focus-next brings the old key back \| enforced at Keymap::bind, keymap.rs:404 \| boundary test a_layer_brings_back_the_old_focus_keys, planned in task 2.2.
- plan-edges: I6: The legacy codes ESC [ 1;3 C/D/A/B read as an arrow with Alt \| enforced at termina parse_csi, a dependency \| boundary test none in scope (a library test); the pty tests of task 2.2 send them.
- plan-edges: No enforcement script exists for these invariants (all are Rust tests), so no probe ran.
- plan-edges: Also silent after the change, outside the delta specs: back_to_the_first_world (crates/mu-tui/tests/app.rs:1924) presses Ctrl+N and then Alt+1 and still passes with no focus move.
- plan-edges: The tests that press Ctrl+N or Ctrl+P and fail loudly after the change (history_keeps_its_invariants, a_focus_change_keeps_each_editor, ctrl_m_sends, each_world_has_its_own_history, the mu-cli \\x0e tests that wait for beta/bryn) need no finding.
- plan-edges: explore.md A6 says the implementation tasks check Alt+Up and Alt+Down by hand in Ghostty, and tasks.md holds no such step.
- plan-fit: Reuse rows match the code: Alt+digit and Alt+Home/End binds in Keymap::default, the \\x1b[1;3H send in crates/mu-cli/tests/client.rs, and the existing history-prev/history-next entries. The change adds no new entry, helper or copy.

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
| openspec/changes/pane-focus-keys/design.md | 9ead4aa336ee064155a20fb56c7265029a02cf14 |  |
| openspec/changes/pane-focus-keys/explore.md | e2df3a2d47ee4a4b46c2b2133c93e095740a75ac |  |
| openspec/changes/pane-focus-keys/proposal.md | 14e23fda5f50e4fa1fb2041eab006d54017b0308 |  |
| openspec/changes/pane-focus-keys/specs/client-config/spec.md | a0b55705374460ab6498e5eb53320645616d4572 |  |
| openspec/changes/pane-focus-keys/specs/client-layout/spec.md | 64f184485355ff6c0b80e81edfaac8191b4a20c0 |  |
| openspec/changes/pane-focus-keys/specs/entry-view/spec.md | ac324274356e872ce5e9befac1ba7208e8fd42c7 |  |
| openspec/changes/pane-focus-keys/specs/key-sequences/spec.md | 8f1c5a21328000b29fbe1b7edbdd344a8d061e89 |  |
| openspec/changes/pane-focus-keys/specs/terminal-client/spec.md | 58c5ae4e05951c4eb98fedc0c792eb08d199f76f |  |
| openspec/changes/pane-focus-keys/tasks.md | sha256:91cf29fbcbd5d8b5bb315cfc05bc97f08e3ef532ec070a5ce3762603ec22c876 |  |
