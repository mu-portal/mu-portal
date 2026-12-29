---
verdict: approve
phase: plan
reviewed_at: 2026-12-29T20:25:04+00:00
head: 1b881ae8a82cab4061a39835f0ce7d60fabde9be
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
| The unsent text of each input editor survives a quit, a crash and a restart of the terminal client. After the next start, each editor of each world holds the text that it held before. | goal | An editor gets its draft back; The client saves while the person types; A quit saves each draft; A draft follows its editor |
| A draft survives a quit and a restart of the client. It also survives a crash, but a draft that is a few seconds old can be lost then. | goal | An editor gets its draft back; The client saves while the person types; A quit saves each draft; A snapshot counts the saves that wait |
| The client keeps one draft for each editor of each world, on the device where the person typed it. | goal | An editor gets its draft back; Each running client holds its own drafts; The file of the drafts is private |
| A sent or cleared editor leaves no old draft behind. | goal | An empty editor has no draft |
| The client saves the unsent text of each editor of each world, its draft, in a private file on the device: `mu/drafts.db` in the data directory. | what-changes | The client saves while the person types; A quit saves each draft; A step through the history changes no draft; A draft with no editor stays; A draft has at most 1 MiB; The client works with no file of the drafts; The file of the drafts is private; The core saves the drafts of a client; A snapshot counts the saves that wait |
| When an editor of a world first shows, it gets its draft back. | what-changes | An editor gets its draft back; Typed text goes below a draft that comes later; A draft follows its editor; The core finds the draft of an editor for a client; Each other change names its parts |
| Two clients on one machine keep their own drafts. A client never takes a draft that another running client holds. | what-changes | Each running client holds its own drafts |
| A draft ends when the person sends or clears the text. | what-changes | An empty editor has no draft; The core saves the drafts of a client |
| Each draft has an id of its own, so that a later change can list the drafts (#1019) or sync them (#378). | what-changes | The core saves the drafts of a client; An empty editor has no draft; A draft follows its editor |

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
| 1 | plan | pass | f764df68f5f3e1b5f07ac3d5f2c3ef674b70e941 | 977c83ff5e8252bca68695440b9c29de71c43b661b34f1f827e13c7f9c04809a | 09d536c72613 | changes-requested | 13 | 0 | 0 | 0 |  |
| 2 | plan | check | 1b881ae8a82cab4061a39835f0ce7d60fabde9be | 26a8fcd7d3bf687dce8866985f25547e22d88fb16cca4e56fc73559fd47518c7 | f2f70b61adff | approve | 0 | 0 | 0 | 0 |  |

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
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/editor-drafts/spec.md","Requirement: A draft follows its editor"],"the client SHALL save the draft with the new name or the new id"] | fixed | 1b881ae8a82cab4061a39835f0ce7d60fabde9be | 1 |  |  | pap-1: No decision saves a draft after a rename of its editor or another id of its world. D6 moves only the state in memory, and D8 saves only an editor whose text changed. A draft that was saved before the rename keeps the old name or id in the file, so the renamed editor is empty after a restart.; ped-2: No decision starts a save after a rename of an editor or another id of the world. D8 saves only a marked editor whose text differs, and a rename or a move changes no text. The row keeps the old name or id, and the draft does not come back after a restart. |
| R-2 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/editor-drafts/spec.md","Scenario: Two worlds"],"- **WHEN** the user quits the client, starts it again and goes to `beta/bryn`"] | fixed | 1b881ae8a82cab4061a39835f0ce7d60fabde9be | 1 |  |  | No step of the covering tasks 3.1 and 4.1 changes the current world, so nothing proves the scenario Two worlds: the ask that a change of the focus starts, and the draft of the second world in the same editor name. |
| R-3 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D7: What the draft text of an editor is"],"The first entry keeps the text before it, and a next entry keeps that same text."] | fixed | 1b881ae8a82cab4061a39835f0ce7d60fabde9be | 1 |  |  | D7 ends a walk only when the text before the walk comes back. A send empties the editor with `set_text` and not with `set_entry`, so the old entry and its old text stay. After `one`, Up, Enter, `two`, Up, the draft is `one` and not `two`, and a quit then loses `two`. |
| R-4 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/editor-drafts/spec.md","Scenario: A save that does not end"],"the client ends after at most 2 seconds of waiting, with the status 0"] | fixed | 1b881ae8a82cab4061a39835f0ce7d60fabde9be | 1 |  |  | Task 3.5 proves the scenario A save that does not end only with the paused clock in mu-tui. That shows the end of the wait, but not that the process ends with the status 0 while the thread of the store is blocked, which is the reason of D4. |
| R-5 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/editor-drafts/spec.md","Requirement: A quit saves each draft"],"it SHALL save each changed text of an editor of a world before it ends"] | fixed | 1b881ae8a82cab4061a39835f0ce7d60fabde9be | 1 |  |  | A save that failed is never tried again. The client compares with the text that it gave to the last save, and the core reports a failure only as a warning. So after one failed write, such as a full disk or a lock of over 5 seconds, a quit with no further edit saves nothing, also if the file works again. A failed end leaves the sent draft in the file in the same way. |
| R-6 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D5: The interface of the core"],"Saves the text, and gives the id of the draft. An empty text ends the draft and gives none"] | fixed | 1b881ae8a82cab4061a39835f0ce7d60fabde9be | 1 |  | scope? deviates-design 0.60 | D5 does not say which id save_draft gives for a text over the limit, and no task tests the text after it. If the call gives none, the client loses the id of the draft that stays: a send of the large text then leaves the old draft, and a next text that fits makes a second one. |
| R-7 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/editor-drafts/spec.md","Requirement: An empty editor has no draft"],"WHEN an editor of a world becomes empty, the client SHALL remove its draft with no wait."] | fixed | 1b881ae8a82cab4061a39835f0ce7d60fabde9be | 1 |  |  | No task tests a send of a history entry that the person did not edit. The editor then becomes empty through set_text and not through set_entry. If the text before the walk stays the draft text, the draft survives the send and comes back after a restart. |
| R-8 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D6: The state of an editor holds its draft"],"If the editor holds text, the draft goes first and that text below it, as `Editors::give_to` joins two texts."] | fixed | 1b881ae8a82cab4061a39835f0ce7d60fabde9be | 1 |  |  | The join of a coming draft with typed text repeats the rule inline in Editors::give_to. That rule is no function, and neither D6 nor task 3.1 extracts it, so the new drafts.rs gets a second copy. |
| R-9 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D5: The interface of the core"],"`Snapshot` gets `drafts_waiting`, the count of the saves that did not end. `StatePart` gets `Drafts`, for an answer that waits"] | fixed | 1b881ae8a82cab4061a39835f0ce7d60fabde9be | 1 |  |  | The closest pattern for ask, answer and take-once is the pictures, not the returned texts. D5 lacks its snapshot count of waiting answers, without which the core names no Drafts part when an answer comes. |
| R-10 | 1 | 1 | suggestion | in-change |  | ["artifact",["proposal.md","Choices that the owner notices"],"a rename of an editor moves only the drafts of the client that ran it"] | fixed | 1b881ae8a82cab4061a39835f0ce7d60fabde9be | 1 |  |  | The proposal tells the owner that a rename moves only the drafts of the client that ran it. At head, each other running client that shows the layout gets the saved rename with its configuration and swaps its editors too, so its drafts also move. |
| R-11 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D3: A lock file tells whether a holder runs"],"read the drafts of the world and the editor, the newest first"] | fixed | 1b881ae8a82cab4061a39835f0ce7d60fabde9be | 1 |  |  | Two free drafts of one editor can have the same changed_ms, and D3 orders them only as the newest first. The take is then not defined, and a store test that puts two drafts in a row can fail by chance. |
| R-12 | 1 | 1 | suggestion | in-change |  | ["artifact",["specs/editor-drafts/spec.md","Scenario: A rename of the editor"],"saves the layout, quits the client and starts it again"] | fixed | 1b881ae8a82cab4061a39835f0ce7d60fabde9be | 1 |  | severity? should-fix 0.74 | A rename in arrange mode that the user does not save, followed by a quit or a kill, leaves the draft under a name that the saved layout does not hold. The next start shows the old name with no draft. The scenario covers only a saved layout, and Not covered does not list this. |
| R-13 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D2: The format 1"],"text TEXT NOT NULL"] | fixed | 1b881ae8a82cab4061a39835f0ce7d60fabde9be | 1 |  |  | The text of a draft has an unbounded domain, and each planned test uses short words. A put and a take must give the same bytes for each text, also with a NUL, a CR, a line break at the end and signs outside ASCII. |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/editor-drafts/.openspec.yaml | b2c211cbaf187a8fa9d46364b2df0c98c641a935 |  |
| openspec/changes/editor-drafts/clarify.md | 60c2f49cc5744c7544db26fa59f25c907f0921c6 |  |
| openspec/changes/editor-drafts/design.md | df859c1e66c9c62610b3f228a62aa64d45ee3917 |  |
| openspec/changes/editor-drafts/explore.md | 585dac73474b9e13b045d728f9d6568be8850550 |  |
| openspec/changes/editor-drafts/proposal.md | e319ccb9f035223b666491b33ccc5f4035a7da9c |  |
| openspec/changes/editor-drafts/specs/client-model/spec.md | 78c78e00b376862c0ff98d10c1c12c7d71562d7e |  |
| openspec/changes/editor-drafts/specs/editor-drafts/spec.md | 207bcf6866d19fd17e1b7839f5344f9bf7d42376 |  |
| openspec/changes/editor-drafts/tasks.md | sha256:fc6d8f3932638666bbbc08ca3347a8feb4216eabb208dc763aa24d57c939753a |  |
