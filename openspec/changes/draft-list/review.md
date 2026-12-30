---
verdict: approve
phase: plan
reviewed_at: 2026-12-30T01:14:58+00:00
head: 9efbe972d8e28222734c65ec2f9faf35ee1657fa
round: 2
next_id: 20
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
| A command opens a modal with the open drafts of this device. Each row shows the editor, the age and the start of the text. | goal | The entry draft-list opens the list; Each row tells a draft from the others; The list follows the client; The core lists the drafts for a client |
| The list has a filter for the world: the current world, one named world, or all worlds. It starts with the current world. | goal | The entry draft-list opens the list; The list steps through the worlds |
| The person selects a draft and pulls it into the editor that had the focus when the list opened. | goal | Enter pulls the draft into the editor; A draft of another editor of the client moves; The client refuses a pull that cannot work; The core pulls a draft for a client |
| One rule for the warning about unsaved drafts: when it shows, when it goes, and what a quit writes to stderr. | goal | A draft that does not load has its own warning; The client works with no file of the drafts; A quit saves each draft; The core names a text that is not saved |
| The guide follows that rule. | goal | task 4.2 |
| The entry `draft-list` opens a list of the drafts of this device, next to the editor. It shows the current world, one named world or all worlds. | what-changes | The entry draft-list opens the list; Each row tells a draft from the others; Typed text narrows the drafts; The list follows the client; The core lists the drafts for a client |
| Enter pulls the selected draft into the editor with the input focus. The text that this editor held stays a draft. | what-changes | Enter pulls the draft into the editor; A draft of another editor of the client moves; The client refuses a pull that cannot work; An empty editor has no draft; The core pulls a draft for a client |
| The entry `draft-next-world` steps the list through the worlds, and `draft-delete` deletes the selected draft after a confirm. | what-changes | The list steps through the worlds; A delete asks first; A delete empties the other editor; The core deletes a draft for a client |
| The client warns about unsaved drafts by one rule. A stored draft that did not load has a warning of its own. | what-changes | A draft that does not load has its own warning; The client works with no file of the drafts |
| A quit writes a line to stderr whenever a text is not saved, also after an earlier warning. | what-changes | A quit saves each draft; The core names a text that is not saved |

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
| 1 | plan | pass | 7830f92559a6c35c013ef542bd269639096d0ce4 | a772fd9b50a3cfa08308a69faf80f550047d3e2ae7255fb235588c31de6fc4d7 | a9f37eb8c95f | changes-requested | 19 | 0 | 0 | 0 |  |
| 2 | plan | check | 9efbe972d8e28222734c65ec2f9faf35ee1657fa | 20dd91b195b7d3464bef1802937912ebf07a74fd184fddc33c5edc07d28ef54d | 3ce7f5b63d25 | approve | 0 | 0 | 0 | 0 |  |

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
| R-1 | 1 | 1 | blocker | deviates-design | unmet-requirement | ["artifact",["specs/draft-list/spec.md","Requirement: A delete empties the other editor"],"IF the text of that editor changed after the list was read, THEN the editor SHALL keep its text, and that text SHALL be a new draft."] | fixed | 5c26817bba86bc9385e2269e254722c95cd3ef26 | 1 |  | scope? in-change 0.86 | D8 compares the other editor with its last save, not with the text of the list. The save timer also runs while the list is open, so 1 second after a refused text `three` comes back, `three` is the last save under the same id. The delete of `two` then removes the row and empties the editor, and `three` is lost. |
| R-2 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/draft-list/spec.md","Requirement: The entry draft-list opens the list"],"It SHALL list the drafts of this device, but not the draft of that editor."] | fixed | 5c26817bba86bc9385e2269e254722c95cd3ef26 | 1 |  |  | No decision saves the editors before the ask for the list. A command typed for over 1 second is already a saved draft. `submit` empties the editor and runs the entry, and only then `follow_drafts` ends that draft. So the list is read first and shows a part of `/draft-list` as its newest, selected row. An unsaved text of another editor is missing or old for the same reason. |
| R-3 | 1 | 1 | blocker | in-change | wrong-behaviour | ["artifact",["specs/draft-list/spec.md","Requirement: Enter pulls the draft into the editor"],"WHEN the user runs `modal-run` on a draft, the client SHALL put its text in the editor that had the input focus when the list opened"] | fixed | 5c26817bba86bc9385e2269e254722c95cd3ef26 | 1 |  |  | D7 pulls the live text of the other editor, not its draft text. If that editor shows an unedited history entry `old` over its draft `two`, the list row shows `two`, but the pull puts `old` into the target. The next save writes `old` over the row and the walk ends, so `two` is lost. |
| R-4 | 1 | 1 | blocker | in-change | wrong-behaviour | ["artifact",["specs/draft-list/spec.md","Scenario: A text that came back"],"the editor of `beta/bryn` holds `three`, and the file holds `three` and not `two`"] | fixed | 5c26817bba86bc9385e2269e254722c95cd3ef26 | 1 |  |  | D8 empties the other editor if its text equals its last save. A refused text is saved 1 second after it comes, also while the list is open, so a delete after that second removes the row and empties the editor. The text `three` is lost. The same happens to a text over the limit and to a text whose save failed, because the client notes both as the last save. |
| R-5 | 1 | 1 | blocker | in-change | drift | ["artifact",["specs/draft-list/spec.md","Requirement: The list follows the client"],"SHALL sit next to the editor by the rules of the history search"] | fixed | 5c26817bba86bc9385e2269e254722c95cd3ef26 | 1 |  |  | Opening the draft list would be a third copy of the open steps of a modal next to the editor (room check, forget completion, set modal, fit). |
| R-6 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D1: The store gets three functions"],"So the next start gives the pulled draft, also after a clock that went back."] | fixed | 5c26817bba86bc9385e2269e254722c95cd3ef26 | 1 |  |  | pap-4: D1 says that the next start gives the pulled draft also after a clock that went back. But step 4 of D7 forces a save within 1 second, and `put` replaces the time of the row with the present clock. The old text of the editor is then newer again, and the next start gives it.; ped-4: The later time of a pulled draft does not hold. After the pull, the client saves the row again, and a put writes the time of the clock over it. After a clock that went back, the old text is then newer, and the next start gives it in place of the pulled one. |
| R-7 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D4: The core says which text is not saved"],"Otherwise it gives the warning of one editor whose text is over the limit, the first one by its world and name."] | fixed | 5c26817bba86bc9385e2269e254722c95cd3ef26 | 1 |  |  | D4 takes the warning from the editors whose text is over the limit, but the set in the core keeps a place after its editor got another name or its world another id. If the text is then cleared under the new name, the old place stays, and a quit with nothing to save writes a line. |
| R-8 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/editor-drafts/spec.md","Requirement: A quit saves each draft"],"Otherwise it SHALL write nothing about the drafts."] | fixed | 5c26817bba86bc9385e2269e254722c95cd3ef26 | 1 |  |  | D4 reads the editors over the limit from the set of the core, and a rename or another id of the world leaves the old key in that set. After a rename and a clear or a send, a quit writes that a draft is not saved, although each text is saved or empty. |
| R-9 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D7: How the client pulls"],"If the text of the target changed since Enter, that text goes below, with `put_below`."] | fixed | 5c26817bba86bc9385e2269e254722c95cd3ef26 | 1 |  |  | Nothing stops a save of the target editor under its old id while the pull runs. The pull sets the holder of that row to null, so the later put changes no row and fails as held by another client. No later write of that id replaces it, so it fails again at each write, and each quit writes a line to stderr. |
| R-10 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","D1: The store gets three functions"],"The new time is `now_ms`, or one more than the newest time of that world and editor if that is later."] | fixed | 5c26817bba86bc9385e2269e254722c95cd3ef26 | 1 |  |  | No task tests a pull at the same millisecond as the save of the old text. The client saves the old text just before the pull, so this case is common. With a comparison that is wrong by one, the two times are equal, and the higher id wins. |
| R-11 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/draft-list/spec.md","Requirement: A delete asks first"],"any other input SHALL end the question and then do what it does with no question"] | fixed | 5c26817bba86bc9385e2269e254722c95cd3ef26 | 1 |  |  | No task tests that typed text or a paste ends the question of a delete. D8 ends it in the function of the modal actions, but a character and a paste go to the modal on another path. If the question stays, a typed character and then Enter delete the draft. |
| R-12 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/draft-list/spec.md","Requirement: Enter pulls the draft into the editor"],"WHILE the pull runs, the list SHALL take only `modal-close` and the quit."] | fixed | 5c26817bba86bc9385e2269e254722c95cd3ef26 | 1 |  |  | No scenario and no task tests what the list refuses while a pull runs, only Esc. A held Enter comes as several presses, so a second pull or a delete can start before the first reply. |
| R-13 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D2: Three steps and one queue of answers in the core"],"Before a pull, the thread runs each failed write again."] | fixed | 5c26817bba86bc9385e2269e254722c95cd3ef26 | 1 |  |  | A pull runs each failed write again, and a pull or a delete can drop the last one. The reply says nothing about these writes, and D3 and D4 read only the answer to a write. So after the repair, `unsaved_draft` still gives the old reason, the warning stays, and the next failed write gives no warning. |
| R-14 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","D9: No new span and no new metric"],"`InUse` and `Gone` count as `ok`, because the file worked."] | fixed | 5c26817bba86bc9385e2269e254722c95cd3ef26 | 1 |  |  | D9 says that the counter counts the three new steps, with `InUse` and `Gone` as `ok`, and no task tests it. I6 has no test, although an existing test already collects the events of the counter. That test names each step and runs only two of the kinds. |
| R-15 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D1: The store gets three functions"],"Checks the holder of `id`. Sets the holder of `leave` to null."] | fixed | 5c26817bba86bc9385e2269e254722c95cd3ef26 | 1 |  | severity? suggestion 0.61 | D1 makes list, pull and remove each judge a row's holder, but names no shared function with newest_free, which already holds the free-or-held rule. |
| R-16 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D4: The core says which text is not saved"],"For a file that did not open, the thread keeps the ids of the drafts that a save named, and an end removes its id."] | fixed | 5c26817bba86bc9385e2269e254722c95cd3ef26 | 1 |  |  | D4 adds a set of draft ids for a file that did not open, a second record of the writes left failed beside Writer::failed, which already keeps one per draft id. |
| R-17 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D5: The argument of draft-list"],"The client checks the name again when the entry runs, because a key can name a world that left."] | fixed | 5c26817bba86bc9385e2269e254722c95cd3ef26 | 1 |  |  | D5 has the client check the world name again but names no core helper; the unknown-world warning is private to mu-model, so mu-tui would copy it. |
| R-18 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D7: How the client pulls"],"Esc during the pull closes the list, and the pull still ends as above."] | fixed | 5c26817bba86bc9385e2269e254722c95cd3ef26 | 1 |  | severity? should-fix 0.64 | D7 does not stop the saves of the target editor while the pull runs. If a changed text is saved under the old id after the pull step, the row has no holder, so `put` fails with `Held`. That write then fails again with each later write, and each quit writes a line. |
| R-19 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Invariants"],"A pull that fails changes no row and no editor."] | fixed | 5c26817bba86bc9385e2269e254722c95cd3ef26 | 1 |  |  | A pull never loses or changes a text, for each order of puts, pulls, deletes and ends. The planned examples cover single steps. |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/draft-list/.openspec.yaml | 3b514ee775e7a232564a9e7d3c6ce24b84911e6a |  |
| openspec/changes/draft-list/clarify.md | 60c2f49cc5744c7544db26fa59f25c907f0921c6 |  |
| openspec/changes/draft-list/design.md | a609f1e978b62289a781e281f5bb7dee3e07204e |  |
| openspec/changes/draft-list/explore.md | 9ff09bd07a0f04a39aa9ee987d56eed2568ae9df |  |
| openspec/changes/draft-list/proposal.md | 1ed6ecd2b42bd988d2bf0029f1c46b4abd8b388b |  |
| openspec/changes/draft-list/specs/client-model/spec.md | de39f213e7722370f24477f806a99d7e327864c6 |  |
| openspec/changes/draft-list/specs/draft-list/spec.md | 27525343bb4b856cf05f76e35d89da7c6c0a0b28 |  |
| openspec/changes/draft-list/specs/editor-drafts/spec.md | 3957063d0051576f29e9142e5fb80af7edb3f099 |  |
| openspec/changes/draft-list/tasks.md | sha256:edaa91d689f55001420be16a368dbde201dc649636cc5a45636d08cf68d5299b |  |
