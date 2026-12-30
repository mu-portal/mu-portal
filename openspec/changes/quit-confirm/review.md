---
verdict: approve
phase: plan
reviewed_at: 2026-12-30T14:20:47+00:00
head: 4790c3427bf514ecfa3d64fb1103e25ff1600508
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

- osr-plan-edges: May a layer bind a key of client-quit to modal-run in [keys.confirm]? It brings back the two presses, and the proposal says that no setting does.

## Intent

| item | source | requirements |
|---|---|---|
| A quit by accident is hard to do. | goal | A key of client-quit opens the confirm box; Only the keys of the confirm context answer the box; Only an answer closes the confirm box |
| A quit on purpose stays quick. | goal | Only the keys of the confirm context answer the box; The command client-quit leaves if nothing is lost |
| A quit never loses the text of an editor without a clear warning. This issue covers the warning and the confirm step. | goal | The confirm box names the lines that the quit drops; The confirm box tells that unsaved drafts are lost; The confirm box starts a save of the drafts; The command client-quit leaves if nothing is lost; A snapshot tells that a draft is not saved |
| a confirm modal should only allow/react to escape ( cancel ), (enter or space) confirm. | goal | Only the keys of the confirm context answer the box; The table keys.confirm binds the keys of the confirm box |
| the first Ctrl+C or Ctrl+D opens a small box. | goal | A key of client-quit opens the confirm box; The default keys of the modal context; The default keys of the completion context; The default keys of arrange mode |
| The box names only what you would lose: lines that are not sent yet, and drafts that could not be saved. | goal | The confirm box names the lines that the quit drops; The confirm box tells that unsaved drafts are lost |
| /client-quit and the list of commands leave at once, and they open the box only if something would be lost. | goal | The command client-quit leaves if nothing is lost |
| There is no setting for the old two presses. | goal | A key of client-quit opens the confirm box |
| **BREAKING** for a person who knows the two presses: a key of `client-quit` opens a confirm box, and no press of that key ends the client. | what-changes | A key of client-quit opens the confirm box; Only an answer closes the confirm box; The default keys of the modal context; The default keys of the completion context; The default keys of arrange mode; Esc keeps the editor; A key that is not a next key ends the sequence |
| In the box, Enter or Space ends the client, and Esc keeps it. Each other key, a paste and the mouse do nothing. | what-changes | Only the keys of the confirm context answer the box; The confirm box names its keys; Only an answer closes the confirm box |
| The box names what the quit loses: the lines that are not sent yet, and a draft that is not saved. | what-changes | The confirm box names the lines that the quit drops; The confirm box tells that unsaved drafts are lost; The confirm box starts a save of the drafts; A snapshot tells that a draft is not saved |
| `/client-quit` and the list of commands end the client at once. If the quit loses something, they open the box. | what-changes | The command client-quit leaves if nothing is lost; A whole name shows its argument and description |
| On a screen under 40 columns or 8 rows, and while the journal loads, the same question shows as one line. | what-changes | A small screen asks in its first row; The box of a catch-up asks in its last part; A small screen takes only a quit and its answer; The client needs a screen of 40 columns and 8 rows; A catch-up takes only a quit and its answer; No input of a catch-up acts after it; A catch-up goes on after a lost stream |
| The table `[keys.confirm]` of a client layer changes the keys of the box. | what-changes | The table keys.confirm binds the keys of the confirm box; A bad binding of a confirm key makes its layer bad; A confirm keymap with no answer is refused; A bad binding of a modal key makes its layer bad; The keys table holds the panes context; A bad key sequence makes its layer bad |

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
| 1 | plan | pass | 0081b8e5d806e745847437d10fb8530a87abf7e7 | f713ddeb9b8b0de3add38a7547591393aa56de9ec0f9880cc5b94bf6b07d5205 | 7092266a88ea | changes-requested | 15 | 0 | 0 | 0 |  |
| 2 | plan | check | 4790c3427bf514ecfa3d64fb1103e25ff1600508 | 1627f7a5424374ad21057b153b52e720d707e1bd5c48563d4ce010d89779e5da | aef017a46c11 | approve | 0 | 0 | 0 | 0 |  |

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
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"a key of `client-quit` opens a confirm box, and no press of that key ends the client."] | fixed | 42ec51d99cb9aaf5d82be672eaeb80bd64cc45af | 1 |  |  | pap-1: Four scenarios of the standing requirement 'The client restores the terminal' end the client with two presses of Ctrl+C. After the change that leaves the client open, and the delta of terminal-client does not modify them.; pap-2: Two scenarios of the standing requirement 'The client turns on the kitty keyboard protocol' end the client with two presses of Ctrl+C. After the change the client stays open, and the delta of terminal-client does not modify them. |
| R-2 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-quit/spec.md","Requirement: Only the keys of the confirm context answer the box"],"a key that the confirm context binds to `modal-run` SHALL end the client"] | fixed | 42ec51d99cb9aaf5d82be672eaeb80bd64cc45af | 1 |  |  | The standing scenario 'Keys that type no text' presses Ctrl+C and then Enter during a catch-up and expects the client to reach the live point. After the change that Enter ends the client, and the delta does not modify the scenario. |
| R-3 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-config/spec.md","Scenario: Space bound to none"],"**THEN** the client still runs, and the box with the title `leave the client?` shows `enter leaves, esc stays`"] | fixed | 42ec51d99cb9aaf5d82be672eaeb80bd64cc45af | 1 |  |  | No task names a test for the scenarios "Space bound to none" and "A key that confirms" of the new table. Task 1.1 tests only mu-config, task 1.2 lists five other scenarios, and task 5.1 builds the docs. |
| R-4 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",[".openspec.yaml","goal"],"quit never loses the text of an editor without a clear warning."] | fixed | 42ec51d99cb9aaf5d82be672eaeb80bd64cc45af | 1 |  |  | D6 counts only the text of an editor of a world. Text typed with no current world has no draft, so a quit loses it and the box names no loss. The goal asks for a clear warning, and no artifact records this exception. |
| R-5 | 1 | 1 | should-fix | in-change | unmet-requirement | ["path","openspec/specs/terminal-client/spec.md",363] | fixed | 42ec51d99cb9aaf5d82be672eaeb80bd64cc45af | 1 |  |  | Six scenarios of two requirements that the change does not modify still end the client with Ctrl+C two times. After the change those two presses leave the box open, so no exit sequence is written. |
| R-6 | 1 | 1 | should-fix | in-change | unmet-requirement | ["path","openspec/specs/terminal-client/spec.md",1223] | fixed | 42ec51d99cb9aaf5d82be672eaeb80bd64cc45af | 1 |  |  | The scenario "Keys that type no text" of an unmodified requirement presses Ctrl+C and then Enter during a catch-up and expects the client to reach the end of the catch-up. After the change that Enter ends the client. |
| R-7 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","Invariants"],"I2: No press of a key of `client-quit` ends the client."] | fixed | 42ec51d99cb9aaf5d82be672eaeb80bd64cc45af | 1 |  |  | Nothing enforces I2 for a key that both tables bind. With "ctrl+c" = "modal-run" in [keys.confirm], or "enter" = "client-quit" in [keys], the second press or the repeat of the held key ends the client. |
| R-8 | 1 | 1 | should-fix | deviates-design | unmet-requirement | ["artifact",["specs/client-commands/spec.md","Requirement: The command client-quit leaves if nothing is lost"],"A line that the user types for the command itself SHALL NOT count as such a text."] | fixed | 42ec51d99cb9aaf5d82be672eaeb80bd64cc45af | 1 |  | scope? in-change 0.80 | D6 joins one global "a write failed" flag with "any editor holds a text", so /client-quit opens the box when every remaining draft is saved. Example: `notes` holds a saved `hi`, the file then takes no write, and the pause saves the typed `/client-quit`, which fails. |
| R-9 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D4: One function opens the question"],"`quit_command` starts the saves too. Then it ends the client if nothing is lost"] | fixed | 42ec51d99cb9aaf5d82be672eaeb80bd64cc45af | 1 |  |  | No test covers /client-quit for a text whose save never started, in a client with no file. The decision reads the last snapshot, and D4 names no new snapshot after `save_drafts`, so the client can end with no question. The scenario with /client-quit and no file has only empty editors. |
| R-10 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/client-quit/spec.md","Requirement: The confirm box tells that unsaved drafts are lost"],"and for a text over 1,048,576 bytes"] | fixed | 42ec51d99cb9aaf5d82be672eaeb80bd64cc45af | 1 |  |  | Only the value one past the limit is tested for the row of a text that is too large. A text of exactly 1,048,576 bytes, which is saved, has no test in the client, so a `>=` in `too_large_draft` would pass every planned test. |
| R-11 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D6: What the quit loses"],"It is true while the core holds the reason of a failed write, or while a client with no file holds a text."] | fixed | 42ec51d99cb9aaf5d82be672eaeb80bd64cc45af | 1 |  |  | D6 states drafts_unsaved as its own rule, a failed write or a text with no file. Drafts::unsaved already holds both terms, and the design does not make the two share them. |
| R-12 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D5: The question takes each input first"],"A key that runs nothing, that no binding silences and that would type a character counts as dropped text"] | fixed | 42ec51d99cb9aaf5d82be672eaeb80bd64cc45af | 1 |  |  | D5 writes the test for dropped typed text a third time. The small screen and the load key path of update.rs each hold it already, and both stay. |
| R-13 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D7: How the question shows"],"The names of the keys come from `keys_of` in the order of the keymap, through `Chord::name`."] | fixed | 42ec51d99cb9aaf5d82be672eaeb80bd64cc45af | 1 |  |  | D7 builds the key names of the box from keys_of and Chord::name, and names no use of first_key, which already gives the first key name of an entry. |
| R-14 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Risks / Trade-offs"],"Each one changes to the box or goes. The tasks name the files."] | fixed | 42ec51d99cb9aaf5d82be672eaeb80bd64cc45af | 1 |  |  | The risk on the tests of the two presses says that the tasks name the files, but no task names crates/mu-cli/tests/presence.rs, whose client then never exits. Only the full check of task 6.1 finds it. |
| R-15 | 1 | 1 | suggestion | in-change |  | ["artifact",["specs/client-commands/spec.md","Scenario: A line waits"],"after the second Enter the client exits with status 0"] | fixed | 42ec51d99cb9aaf5d82be672eaeb80bd64cc45af | 1 |  |  | A held Enter on /client-quit can answer the box that it opens. The terminal repeats the key as further presses, so the repeat confirms and the lines that wait are lost before a person reads the box. |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/quit-confirm/.openspec.yaml | e74b895361a4072a12cf6f4ad4a5c7e801dcf704 |  |
| openspec/changes/quit-confirm/clarify.md | 588e9cf459ef9baf3a9857df468b58ad5d36c90a |  |
| openspec/changes/quit-confirm/design.md | 352c4fbeb6516f9959af6077f40780bd9f957867 |  |
| openspec/changes/quit-confirm/explore.md | 9c5f1ab07cb2eef4c1db0dd301f535e180c403cb |  |
| openspec/changes/quit-confirm/proposal.md | 4e104e511031cfb454583f490fc9bbb665bcba5a |  |
| openspec/changes/quit-confirm/specs/client-commands/spec.md | d9807338ada08995383f45d93a9329f3ad3848c7 |  |
| openspec/changes/quit-confirm/specs/client-config/spec.md | 6fa43553941b51114fcb1db4c55665566f222f30 |  |
| openspec/changes/quit-confirm/specs/client-layout/spec.md | 6337ed8653ab806a8b2f8acbc93909a6f90f5e76 |  |
| openspec/changes/quit-confirm/specs/client-model/spec.md | d7bdbacd1f4fde9f9c2bed7016892a3a100b766f |  |
| openspec/changes/quit-confirm/specs/client-notices/spec.md | 35c31f8f34607a9dc23970b110cc94dcba5cc194 |  |
| openspec/changes/quit-confirm/specs/client-overlay/spec.md | 362603e809db53574def16309a7e929f329613d5 |  |
| openspec/changes/quit-confirm/specs/client-quit/spec.md | e13622b49f1fb5b24ae9e72ecb3a8a6056ff364d |  |
| openspec/changes/quit-confirm/specs/command-completion/spec.md | aa88325a4064d7eb803d9d1520e8903165974855 |  |
| openspec/changes/quit-confirm/specs/history-search/spec.md | 93ae115e10745e2af18a3ba1e7f6f85ba32c1a5a |  |
| openspec/changes/quit-confirm/specs/key-sequences/spec.md | eeca930b70dc917a328ef6830cd57374b2d901da |  |
| openspec/changes/quit-confirm/specs/layout-editing/spec.md | 8e8a9d1bdf1c43289f1c104d108d64519ab5311c |  |
| openspec/changes/quit-confirm/specs/terminal-client/spec.md | d1adce1f4e92e0511012575985c10fab78dded07 |  |
| openspec/changes/quit-confirm/tasks.md | sha256:f8cffb1bb5eea171ae4936d77f0a4a7a07a4fb40832d812908d7254f82ad919d |  |
