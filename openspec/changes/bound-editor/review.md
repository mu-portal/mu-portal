---
verdict: approve
phase: plan
reviewed_at: 2026-12-31T20:01:40+00:00
head: 44f9d7f6577879bc075235070c8c61817c575159
round: 2
next_id: 18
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

- osr-plan-edges: Alt+Enter in a bound editor sends one page for each line. When the first page went and the second is refused or lost, does the whole typed text come back, so that a second send repeats the first page, or only the lines that did not go?

## Intent

| item | source | requirements |
|---|---|---|
| A player wants to type in an editor below a pane and send to the conversation that the pane shows, without the command and the names of the page. | goal | A bound editor takes the tab in front as its target; A bound editor sends a page to its target; A layout can set the target of an editor |
| If typing to Bob, and I then tab to Joe's tab, shouldn't the bound editor clear ( or restore what might've bene previously typed and waiting there )? And then a tab back to Bob restores the previous 'draft' ? | goal | Each conversation has its own unsent text; An editor gets its draft back |
| I want a golden copy though of what went to/from the server | goal | A typed record keeps the destination |
| A layout can bind an editor to an output with `group = "player"`, with `[editors.<name>]` `to`. The command `/editor-set <editor> to <output\|none>` sets and removes the binding. | what-changes | A layout can set the target of an editor; The editor-set command sets the target of an editor; A rename keeps a binding |
| A bound editor sends to the conversation of the tab in front of that output, as a page. A line with no leading `/` is page text. | what-changes | A bound editor takes the tab in front as its target; A bound editor sends a page to its target; The send keys keep their line breaks; A bound editor with no target sends nothing; A layout can hold several editors |
| On the tab `all`, `name=text` starts a new page. The pane stays on `all`. | what-changes | The tab all starts a new page |
| The line below a bound editor names the target. mu adds a line when the editor has none. | what-changes | The label names the target; A long label still counts the persons; A rule lies between each two panes |
| Each conversation has its own unsent text and its own history. A tab with unsent text shows a mark, `~` by default. | what-changes | Each conversation has its own unsent text; Each conversation has its own history; A tab with unsent text shows a mark; A returned page goes back to its conversation; An editor gets its draft back; A draft of a conversation goes only to that conversation; A layout can hold several editors |
| `/pane-tab-send` in a bound editor takes the pane of that editor. The pane tab keys step that pane. | what-changes | The entry pane-tab-send writes a page for the tab; The entry pane-tab-send refuses with a reason; The pane tab keys step the output of a bound editor |
| The journal keeps the destination with the record of the typed text. The sent lines and the lines of the game stay as they are. | what-changes | A typed record keeps the destination |
| A text that starts with `p <names>=` or `page <names>=` goes as typed from a bound editor. | what-changes | A page command goes as typed; The send keys keep their line breaks |
| A pane keeps its conversation tabs through a layout change that leaves its contents alone. This holds for every pane with tabs. | what-changes | A tab lasts until the layout on the screen changes |
| The words of the label and the mark are settings, and the theme styles them. | what-changes | The table editor-target sets the label and the mark; The fields of a client layer; The label of a bound editor has a style; The draft mark has a style |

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
| 1 | plan | pass | a368b1f3ff965bc1ecb90fa78632dd5ff58e352d | 82215eca6b68fde66c87cc26b6aace8887c6275f587132b420d703fc47a85941 | 044ae0dcc612 | changes-requested | 17 | 0 | 0 | 0 |  |
| 2 | plan | check | 44f9d7f6577879bc075235070c8c61817c575159 | c39cbe8f408440c8122af82520b025a4810782b76749ac6bebf4fffe43cf80c9 | d08348906551 | approve | 0 | 0 | 0 | 0 |  |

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
| R-1 | 1 | 1 | blocker | in-change | wrong-behaviour | ["artifact",["specs/editor-targets/spec.md","Requirement: Each conversation has its own unsent text"],"the editor SHALL keep the text for the old target and show the text for the new one"] | fixed | 44f9d7f6577879bc075235070c8c61817c575159 | 1 |  |  | No decision gives the open history walk a target. A world has one walk with one kept draft, so Up on Bob, a click on Joe and then Down put Bob's unsent text into the editor on Joe, and a send to Joe records it. |
| R-2 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/editor-targets/spec.md","Requirement: Each conversation has its own history"],"The text that a bound editor sends or runs SHALL go into the history of its target, as the editor held it."] | fixed | 44f9d7f6577879bc075235070c8c61817c575159 | 1 |  |  | pap-2: D5 keeps one list for each world and does not change its rule for equal texts. That rule drops `yes` to Joe directly after `yes` to Bob, so Joe's history lacks it and no typed event is recorded for it.; ped-2: No test sends the same text to two targets in a row. `History::push` and `arrive` drop a text equal to the newest entry of the world, so `yes` to Bob and then `yes` to Joe leaves no `yes` in the history of Joe, and no typed event for it. |
| R-3 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/draft-list/spec.md","Scenario: Pull a page into an ordinary editor"],"the main editor is empty, the list is still open, and a warning line holds `Bob`"] | fixed | 44f9d7f6577879bc075235070c8c61817c575159 | 1 |  |  | D2 makes the lower-case sorted key the persons of a target, but the draft list must show `Bob` for a draft whose tab may not exist. No decision says which spelling D6 and D7 store, or how a stored spelling matches a tab. |
| R-4 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["explore.md","Not yet specified"],"The core sends to the tab that the client showed."] | fixed | 44f9d7f6577879bc075235070c8c61817c575159 | 1 |  |  | The exploration says that the core sends to the tab that the client showed. D3 passes only the editor. Ordinary text has no check of the shown layout or tab today, so a layout change from another device can send a page to a conversation that the label did not name. |
| R-5 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","Invariants"],"I2: A text of one target shows in no editor with another target. Enforced: `crates/mu-tui/src/model/editors.rs`."] | fixed | 44f9d7f6577879bc075235070c8c61817c575159 | 1 |  |  | I2 is not held by editors.rs alone: an open history walk keeps one unsent text for each world in History, with no target. Up in `reply` on Bob and then Down in another editor or on another tab gives that place the unsent text of Bob. A send and `end_walk` also put that text into the history with no target. |
| R-6 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/client-config/spec.md","Requirement: The table editor-target sets the label and the mark"],"Each SHALL have at most 64 characters and no control character, and `label` SHALL hold `{tab}` one time."] | fixed | 44f9d7f6577879bc075235070c8c61817c575159 | 1 |  |  | The limits of `[editor-target]` have no test. Task 4.2 tests a label with no `{tab}` only. The texts of 64 and 65 characters, a control character, two times `{tab}` and the empty `draft-mark` are not in a task. The repository tests these edges for the label of the tabs. |
| R-7 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/input-history/spec.md","Requirement: A typed record keeps the destination"],"The server SHALL keep it with the `typed` event and give it back with that event."] | fixed | 44f9d7f6577879bc075235070c8c61817c575159 | 1 |  |  | The fill from the journal also drops a text equal to the one it kept last, with no look at the target, and the living requirement "The fill keeps the rules of the history" says so. The delta does not modify it, and `the_history_after_a_restart` uses two different texts. After a restart, one of two equal texts to Bob and Joe is gone. |
| R-8 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","Invariants"],"I3: The page line of a bound editor is in no history."] | fixed | 44f9d7f6577879bc075235070c8c61817c575159 | 1 |  |  | I3 is not tested for `/pane-tab-send` in a bound editor. `tab_send` gives the page line to `send_text`, which records it in the history of the world, so Up in the main editor offers `page Bob=hi`. The test `a_bound_editor_picks_the_pane` asserts the player event only. |
| R-9 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/editor-targets/spec.md","Requirement: A bound editor sends a page to its target"],"the core SHALL write the page form of the world of that tab, with the names of the tab and the text, and send it to that world."] | fixed | 44f9d7f6577879bc075235070c8c61817c575159 | 1 |  |  | The empty text is not planned for a conversation. Only the tab `all` refuses a page with no text. Enter in an empty bound editor, and each blank line of Alt+Enter, writes `page Bob=` by the text of the requirements, while `/pane-tab-send` refuses an empty text today. |
| R-10 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D3: One function writes what a bound editor sends"],"A page command is `p` or `page` in any case, spaces,"] | fixed | 44f9d7f6577879bc075235070c8c61817c575159 | 1 |  |  | No test puts the first `=` after a line break. D3 reads a page command as `p` or `page`, a text with no `=`, and `=`, so on the tab of Bob the text `page 3 is good`, a line break and `x=1` counts as a page command and goes to the game as typed, not to Bob. On the tab `all`, the line break becomes a part of a name. |
| R-11 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D7: The drafts file gets a column of the target"],"`\\"none\\"`, `[]` for the tab `all`, or the names."] | fixed | 44f9d7f6577879bc075235070c8c61817c575159 | 1 |  |  | The saved target is "the names", but the key of a conversation is lower case and sorted, and a tab takes the first spelling that it sees. The plan does not say which form the draft and `mu.typed_to` hold, and no test restarts with another spelling or order. A draft saved for `Carol+Bob` is lost to a tab that comes back as `bob+carol` if the display names are compared. |
| R-12 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/client-layout/spec.md","Requirement: A tab lasts until the layout on the screen changes"],"Another change of the layout SHALL keep the tabs."] | fixed | 44f9d7f6577879bc075235070c8c61817c575159 | 1 |  |  | Four existing tests assert that a layout change with the same table of the output drops its tabs, and the modified requirement now keeps them. Task 3.1 names `a_new_layout_drops_the_tabs` as if it were new, and says nothing of the others: `a_new_layout_gives_new_tab_ids`, `a_line_after_a_layout_change_keeps_its_tab` and `a_new_layout_drops_the_state_of_each_tab`. |
| R-13 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/layout-editing/spec.md","Requirement: A rename keeps a binding"],"WHEN an editor is renamed, the client SHALL move its table to the new name."] | fixed | 44f9d7f6577879bc075235070c8c61817c575159 | 1 |  |  | The rename of an editor has no scenario and no named test. Task 2.1 plans the moves on a rename, and its one rename test renames the output. A build that leaves `[editors.reply]` behind on `/block-rename reply answer` passes, and the editor then sends its text to the world as typed. |
| R-14 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D3: One function writes what a bound editor sends"],"Each other text is page text, written with the page"] | fixed | 44f9d7f6577879bc075235070c8c61817c575159 | 1 |  |  | D3 writes a page line for a tab (world found, page form checked, form written) in the new target module, while reply_check of pane-tab-send keeps its own copy of the same chain. D3 shares only the choice of the pane, and Reuse says the module follows tab_commands.rs, not that both call one function. |
| R-15 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D10: The words and the styles are settings"],"`[editor-target]` follows `[editor-counts]`: the same layer merge"] | fixed | 44f9d7f6577879bc075235070c8c61817c575159 | 1 |  |  | editor-target.label is a new brace template with {tab}, but D10 follows [editor-counts], which has no template. The existing checked template of [tabs] label (Label, 64 characters, {{ and }} escapes, unknown field refused) is not named, so a second template rule would be written. |
| R-16 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D8: A sent page remembers where it came from"],"The client keeps, for each line that waits for the server, the target and the typed text of a bound"] | fixed | 44f9d7f6577879bc075235070c8c61817c575159 | 1 |  |  | D8 has the client keep target and typed text for each waiting line, but names neither the existing return path (Sends, Returns, take_returned, put_back) nor a reason to stand beside it. That path gives a refused line back by world, so a separate store can leave the page line in another editor or history. |
| R-17 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D9: The label and the row under a bound editor"],"starts on the rule below, and the counts get the columns that the label leaves."] | fixed | 44f9d7f6577879bc075235070c8c61817c575159 | 1 |  |  | The long label must end with an ellipsis, but D9 and Reuse name only the counts, which cut no text. The repository already has Profile::cut and text_row::ELLIPSIS for a cut by terminal cells. |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/bound-editor/.openspec.yaml | 5c8534c22180c2ea1d6e9f4f49262462ebc0a4f8 |  |
| openspec/changes/bound-editor/clarify.md | 2da53c7c5e8387b2044f6c6c567b8bbbb7a2c4bc |  |
| openspec/changes/bound-editor/design.md | 320ccd8d4d8bde9a790929f0398c48bad50886a0 |  |
| openspec/changes/bound-editor/explore.md | 5dc0608b59de645bfe0e60078dd35fbe57479828 |  |
| openspec/changes/bound-editor/proposal.md | 3dc017eac2db2366796cef501ef3e781b42e12ad |  |
| openspec/changes/bound-editor/specs/client-config/spec.md | 65edb0a71c5ba7273d3cf221f0ac66834d84dacb |  |
| openspec/changes/bound-editor/specs/client-layout/spec.md | 17fe2117595bdca16138976295e6b8d6cf994d9c |  |
| openspec/changes/bound-editor/specs/client-model/spec.md | b62b060167a11b44d34d1c3592831d816243d3e6 |  |
| openspec/changes/bound-editor/specs/client-theme/spec.md | 758b1a0945c5c0ec751f37303ab22f48d646722c |  |
| openspec/changes/bound-editor/specs/draft-list/spec.md | 812d4b21cfaa761f4d7523449260a39836b7877b |  |
| openspec/changes/bound-editor/specs/editor-drafts/spec.md | 344da383de621363bce92e9154a7d77d877250b9 |  |
| openspec/changes/bound-editor/specs/editor-targets/spec.md | bf131e894ae79ce0adbb49a74ba83c649fd156a5 |  |
| openspec/changes/bound-editor/specs/input-history/spec.md | 6a5fa92d20f62fe5ec9489eab5cd554645165fe0 |  |
| openspec/changes/bound-editor/specs/layout-editing/spec.md | 97a2bc65b507144165d3c2026e3f3815b1092b3c |  |
| openspec/changes/bound-editor/specs/terminal-client/spec.md | c31141e29ec010b4bec03953881cb148a0a26bc7 |  |
| openspec/changes/bound-editor/tasks.md | sha256:a5abd9b88c0b42836d3039c99b4cd29c41a582810fb4e3e04e2cf2a38f89b0f1 |  |
