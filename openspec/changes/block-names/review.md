---
verdict: approve
phase: plan
reviewed_at: 2026-12-22T00:12:10+00:00
head: 8c8049e9cbc0d1b095543decefd86a0f034b0b2f
round: 2
next_id: 22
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

- osr-plan-edges: When an output with a name that the player chose and with no table is renamed onto a leftover table, does it take the streams of the leftover, or does it keep the streams that it showed? C3 and C6 of explore.md give different answers.

## Intent

| item | source | requirements |
|---|---|---|
| A rename in arrange mode: pick a pane, press a key, type the name, press Enter. | goal | Arrange mode renames the picked block; The text line of arrange mode takes the text keys |
| A rename command in the client and in mu layout, which keeps the settings and the lines and updates the anchors in the other lines of the plan. | goal | The block-rename command renames a block; A rename keeps what a pane shows; A rename onto a leftover table says which table stays; A bad or taken name renames nothing; mu layout block-rename renames a block; A renamed block keeps its lines |
| A way to say what a pane shows while in arrange mode, for example: add a pane, name it channels, point it at chan-*. | goal | Arrange mode sets what a pane shows; The show line lists the streams that the client saw; A placed new block stays picked |
| And maybe arrange needs an explicit save key? | goal | The save key saves and Esc restores; The default keys of arrange mode |
| Also - what names the layout itself? | goal | The last row names the layout; Arrange mode saves the layout under a new name |
| A new command `/block-rename <id> <name>` and a new verb `mu layout block-rename <layout> <id> <name>` give a block on the screen another name. The line of the block and each anchor that names it change in place, and its size and table go with the name. | what-changes | The block-rename command renames a block; A rename keeps what a pane shows; A rename onto a leftover table says which table stays; A bad or taken name renames nothing; mu layout block-rename renames a block |
| A renamed pane keeps its lines and tabs, and a renamed editor keeps its text and the input focus, on every client that shows the layout. | what-changes | A renamed block keeps its lines; Other clients follow a rename |
| Arrange mode gets three text lines: `,` names the picked block, `.` sets the streams that the picked output shows, and `w` saves the layout under a new name. | what-changes | Arrange mode renames the picked block; Arrange mode sets what a pane shows; Arrange mode saves the layout under a new name; The text line of arrange mode takes the text keys; The default keys of arrange mode |
| The `.` line lists the streams of the lines that the client got, and Tab completes them. | what-changes | The show line lists the streams that the client saw |
| A block that arrange mode just placed stays picked. | what-changes | A placed new block stays picked |
| The last row of arrange mode shows the name of the layout. | what-changes | The last row names the layout |
| **BREAKING** The default key of `arrange-save` is Ctrl+S, no longer Enter. Enter only accepts a text line. | what-changes | The save key saves and Esc restores; The default keys of arrange mode; The text line of arrange mode takes the text keys; A border can move in arrange mode; A change keeps the other lines of the plan; Arrange mode marks each block; Each finished change saves the layout; The start of arrange mode ends a drag of a border; An arrange keymap with no key to leave the mode is refused |
| **BREAKING** `w` no longer picks a pane, so 21 letters pick panes, and the marks after `v` move by one letter. | what-changes | The default keys of arrange mode |
| The API gets the renames of a save, and the server passes them to the other clients. No stored file gets a new field. | what-changes | The server passes the renames of a save; Other clients follow a rename |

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
| 1 | plan | pass | dc3407c3d8b4825f8888b236e3d817a46c58298b | 2a5af716c933471c650776e611b51de6de9002b97d5cd0853e544fb57da1810e | 3865a8a46ff7 | changes-requested | 21 | 0 | 0 | 0 |  |
| 2 | plan | check | 8c8049e9cbc0d1b095543decefd86a0f034b0b2f | a55aff35b077d0ba6fb12e32b5fef988ead2e5ccd02b2cd60a04b3e7242cdc6f | 055e13425bdb | approve | 0 | 0 | 0 | 0 |  |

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
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["design.md","D2: The save carries the renames, and the server keeps them in memory"],"For each save with renames the server keeps a step: the version before (empty for a built-in layout), the version after and the renames."] | fixed | 1107372c4fefe5baf0df196967db7cfc0a296f1a | 1 |  | severity? should-fix 0.63 | D2 keeps a step only for a save with renames, so one plain save after a rename breaks the walk by version. A client that takes both saves in one configuration then applies no rename. |
| R-2 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/layout-editing/spec.md","Requirement: A rename keeps what a pane shows"],"Otherwise it SHALL write `show` with the old name, and for the old name `main` with `main` and `notices`."] | fixed | 1107372c4fefe5baf0df196967db7cfc0a296f1a | 1 |  |  | pap-2: Two requirements give different results for an output with no table and a name that the player chose, when the new name has a leftover table: one writes show with the old name, the other takes the leftover. D1 names both rules and no order.; ped-2: For an output with a name that the player chose, or main, with no table, a rename onto a leftover table falls under two requirements that cannot both hold: write show with the old name, and take the leftover. The scenarios use only main-2, where the first rule does not apply. |
| R-3 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"The last row of arrange mode shows the name of the layout."] | fixed | 1107372c4fefe5baf0df196967db7cfc0a296f1a | 1 |  |  | The delta leaves three standing requirements that fix the exact text of the last row, with no layout name and with enter save. The new requirement The last row names the layout cannot hold together with them. |
| R-4 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"`w` no longer picks a pane, so 21 letters pick panes, and the marks after `v` move by one letter."] | fixed | 1107372c4fefe5baf0df196967db7cfc0a296f1a | 1 |  |  | The standing requirement The default marks skip the movement letters still binds 22 letters, w among them, to pick entries. The change takes w away and does not modify it. |
| R-5 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"The default key of `arrange-save` is Ctrl+S, no longer Enter."] | fixed | 1107372c4fefe5baf0df196967db7cfc0a296f1a | 1 |  | severity? should-fix 0.61 | Three more standing scenarios need Enter as the default key of arrange-save, one of them in the capability entry-view that the proposal does not list. They fail when Ctrl+S is the default. |
| R-6 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/layout-editing/spec.md","Requirement: A placed new block stays picked"],"WHEN arrange mode places a block that was not on the screen, that block SHALL stay picked."] | fixed | 1107372c4fefe5baf0df196967db7cfc0a296f1a | 1 |  |  | The map gives D4 to A placed new block stays picked and The last row names the layout, but D4 decides only the text line. Today each good change ends the pick, so the first requirement needs a decision that is not there. |
| R-7 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-layout/spec.md","Requirement: Other clients follow a rename"],"the client SHALL apply each one that it has not applied, in their order, as for its own rename"] | fixed | 1107372c4fefe5baf0df196967db7cfc0a296f1a | 1 |  |  | A save with no rename after a save with one breaks the path of versions, so a client that gets only the newest configuration applies no rename and shows an empty pane. D2 keeps a step only for a save with renames, and the watch gives only the latest state. |
| R-8 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/layout-editing/spec.md","Requirement: The default keys of arrange mode"],"`,` `rename`, `.` `show`, `w` `save-as`, `=` `stack`"] | fixed | 1107372c4fefe5baf0df196967db7cfc0a296f1a | 1 |  |  | The change takes `w` from the pick entries, but the requirement "The default marks skip the movement letters" is not in the delta. It still binds 22 letters to arrange-pick-1 to arrange-pick-22, and an existing test holds z on slot 22. |
| R-9 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/layout-editing/spec.md","Requirement: The last row names the layout"],"The last row of arrange mode SHALL show the name of the layout on the screen after `ARRANGE`."] | fixed | 1107372c4fefe5baf0df196967db7cfc0a296f1a | 1 |  |  | The requirements that fix the text of the last row stay unchanged and contradict the new label and save key. Their scenarios ask for ` ARRANGE  mark pick` and `enter save`, and two rebind scenarios unbind only Enter, so Ctrl+S would still be the first key of save. |
| R-10 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D4: A text line of arrange mode is one editor of one row"],"an `EditorState`, as the search view does"] | fixed | 1107372c4fefe5baf0df196967db7cfc0a296f1a | 1 |  |  | D4 and Reuse say that the search view holds an EditorState. It holds a plain String that takes text only at its end, so a text line built after it gives the editor entries nothing to edit. |
| R-11 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/config-store/spec.md","Requirement: The server passes the renames of a save"],"`SaveLayout` SHALL take an optional list of renames, each an old and a new block id, at most 64."] | fixed | 1107372c4fefe5baf0df196967db7cfc0a296f1a | 1 |  |  | No scenario, decision or task handles the limits of the list of renames. A session of arrange mode has no limit of steps, so its save can carry 65 renames, and nothing says if the client joins them or the server refuses the save and the player loses the session. The 33rd save has no test either. |
| R-12 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/layout-editing/spec.md","Requirement: The text line of arrange mode takes the text keys"],"each key that types a character SHALL add it to the line"] | fixed | 1107372c4fefe5baf0df196967db7cfc0a296f1a | 1 |  |  | A letter that the player bound to arrange-save or arrange-cancel is a step and a character at the same time. By D4 it saves or closes the line, so the player cannot type it in a name. The spec and a test already use `s` as the save key, and the test of I4 uses only the default keys. |
| R-13 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/client-layout/spec.md","Requirement: A renamed block keeps its lines"],"its panes SHALL keep their lines, unfinished line and tabs under the new name"] | fixed | 1107372c4fefe5baf0df196967db7cfc0a296f1a | 1 |  |  | Nothing keeps the tabs of a renamed pane. The core drops each tab with its lines when the layout gets a new id, and a rename gives a new id, so a swap of keys does not save them. The main spec still asks for that drop, and no scenario of the change tests a tab or an unfinished line. |
| R-14 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","Invariants"],"I1: A rename keeps the shape of the screen."] | fixed | 1107372c4fefe5baf0df196967db7cfc0a296f1a | 1 |  |  | The block in front of a stack is stored by block id, and no decision moves it. After a rename of the front block or of the first block of a stack, the stack shows its first block again, so the renamed pane goes out of sight. The test of I1 compares solved panes, which hold no front, so it passes. |
| R-15 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D2: The save carries the renames, and the server keeps them in memory"],"the version before (empty for a built-in layout), the version after and the renames"] | fixed | 1107372c4fefe5baf0df196967db7cfc0a296f1a | 1 |  |  | The empty version is the null case of the path, and no test holds it. A new layout has the empty version before it, and a client that never held that layout has no version for it either. So a client that goes from `mine` to it for the first time applies its old renames and moves the lines of the `main-2` of `mine` away. |
| R-16 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/layout-editing/spec.md","Requirement: A bad or taken name renames nothing"],"A new name that is the old name, also in another case, SHALL change nothing with no notice."] | fixed | 1107372c4fefe5baf0df196967db7cfc0a296f1a | 1 |  | severity? suggestion 0.61 | The scenario "The same name" uses `main-2`, the one kind of name for which a rename writes no `show`. The input that can fail is a name that the player chose, or `main`, with no `show`: `/block-rename notices NOTICES` writes `show = ["notices"]` and saves, and the planned test still passes. |
| R-17 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D4: A text line of arrange mode is one editor of one row"],"The state of arrange mode gets an optional text line with its kind (name, show, layout name) and an `EditorState`, as the search view does."] | fixed | 1107372c4fefe5baf0df196967db7cfc0a296f1a | 1 |  |  | D4 and Reuse name the search view as the pattern for an EditorState text line, but it holds a String. The editor entries act only on model.pose(), and no task reuses that dispatch for the line. |
| R-18 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D1: The rename is one change of the layout"],"An id is a name that mu gave if the block is an output and the id is `main-` and a number from 2."] | fixed | 1107372c4fefe5baf0df196967db7cfc0a296f1a | 1 |  |  | D1 in mu-config states the form of a name that mu gave (main-<n> from 2) a second time. addable in mu-tui builds that form, and the plan does not share the two. |
| R-19 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D1: The rename is one change of the layout"],"It writes `show` for a name that the player chose (`main` gets `main` and `notices`)"] | fixed | 1107372c4fefe5baf0df196967db7cfc0a296f1a | 1 |  |  | D1 writes `main` and `notices` as the show of a renamed main, a second copy of the default-show rule that OutputTable::takes holds. |
| R-20 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D1: The rename is one change of the layout"],"`Changed` says whether a leftover table was taken or replaced, and the caller turns that into the notice."] | fixed | 1107372c4fefe5baf0df196967db7cfc0a296f1a | 1 |  | severity? suggestion 0.65 | D1 leaves the leftover-table notice to each caller (client command, arrange mode, mu layout verb), so its text gets several copies. The rewrite notice uses one shared constant. |
| R-21 | 1 | 1 | should-fix | in-change | drift | ["artifact",["tasks.md","4. Arrange mode"],"Add the `show` line with its list and Tab, and the save-as line."] | fixed | 1107372c4fefe5baf0df196967db7cfc0a296f1a | 1 |  |  | The Tab completion of the `.` line names no matcher, in Reuse, D4, D5 or task 4.3. mu has one rank for completion, palette and history search, which the line should use. |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/block-names/.openspec.yaml | ffd4c78e827c352d24c3ed530e2a32055ef1798f |  |
| openspec/changes/block-names/clarify.md | 118c0d2ebd7c92d2859c7e532e8bf7224f820780 |  |
| openspec/changes/block-names/design.md | 886b2334200cd92aa9385445d0d292d9f413c033 |  |
| openspec/changes/block-names/explore.md | 5d0180cf23a360ce311389b03023c4be6464cbcc |  |
| openspec/changes/block-names/proposal.md | d3055a5654f8a31529faaba58f380abaa98156f7 |  |
| openspec/changes/block-names/specs/client-config/spec.md | 4886a693ceb45680b73422a415c1680e256d9ac5 |  |
| openspec/changes/block-names/specs/client-layout/spec.md | e847b6a851943beb78e0a0a9127942496c791bbb |  |
| openspec/changes/block-names/specs/config-store/spec.md | 4381fdd140fe42545bd206bf8c308993ef67d6b3 |  |
| openspec/changes/block-names/specs/entry-view/spec.md | ebe7082cf96a07cc73b2ea5bbdf4fd40077bf13d |  |
| openspec/changes/block-names/specs/key-sequences/spec.md | 5be52a8862d09040b1f48c1db2f5f421333fd54f |  |
| openspec/changes/block-names/specs/layout-editing/spec.md | 7c768679e049c593fbd3d87cec80d2e0bc963d76 |  |
| openspec/changes/block-names/tasks.md | sha256:df80fb8c35a590a2bef3b3b25da42c46fb0ab7475a75ce80e1825fa955a355d1 |  |
