---
verdict: approve
phase: plan
reviewed_at: 2026-12-21T01:06:59+00:00
head: ed603adf2a52b234ae5dcd61aad39104f6de7801
round: 2
next_id: 15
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
| The change lets the table of an output set `group`. | goal | An output can group its lines in tabs; A bad group makes its layout bad; The output-set command sets the group; The table of an output in the API carries its group; The flag group of mu layout output-set takes the value of the command |
| A pane then gets one tab for each stream or for each person. | goal | A group by stream gives a tab for each stream; A group by player gives a tab for each set of other persons; A pane with a group shows its tabs in the title row; A snapshot gives the tabs of a pane; A tab of an output with worlds belongs to one world; A pane keeps at most 32 tabs; A tab lasts until the layout on the screen changes; An event of a page names its other persons; Page names are not stored and change no other name; The names of a page come from each group of the match; The page patterns of the built-in types find both sides of a page; The entry tab-next shows the next tab; A key or a click picks the block of a stack; A command says which tab the client showed; A step of a tab needs the shown tab; The entries of a tab are in the group Blocks; The default sequences of the panes; mu world match --pages shows the other persons of each line |
| The tab of a person also gets a reply. | goal | The entry tab-send writes a page for the tab; The entry tab-send refuses with a reason; The entry tab-send needs the shown tab; Each built-in type sets its page form; ListWorlds gives the page form of a world; The keys reply and pages of the table names; A bad page form or page pattern is an error; A later layer replaces the page form and the page patterns |
| The table of an output can set `group`. The values are `stream` and `player`. | what-changes | An output can group its lines in tabs; A bad group makes its layout bad |
| A pane of an output with a `group` has tabs. The first tab is `all`, and it shows each line of the output. | what-changes | An output can group its lines in tabs; A snapshot gives the tabs of a pane |
| With `group = "stream"`, each stream that the output shows gets a tab with its first line. | what-changes | A group by stream gives a tab for each stream |
| With `group = "player"`, each set of other persons of a page gets a tab with the first such line. | what-changes | A group by player gives a tab for each set of other persons |
| The title row of the pane names each tab. The name of the tab that shows is in square brackets, as for a stack. | what-changes | A pane with a group shows its tabs in the title row |
| The event of a page names its other persons in a new field `page_names`, for a page that the player gets and for the echo of a page that the player sends. The new key `names.pages` of a world holds the patterns that find them, and each built-in type sets it. | what-changes | An event of a page names its other persons; Page names are not stored and change no other name; The names of a page come from each group of the match; The keys reply and pages of the table names; A bad page form or page pattern is an error; A later layer replaces the page form and the page patterns; The page patterns of the built-in types find both sides of a page |
| Each built-in type sets the page form `names.reply`, such as `page {names}={text}`. A later layer can replace it. The server gives it to a client as a new field `reply_form` of a world in `ListWorlds`. | what-changes | Each built-in type sets its page form; A later layer replaces the page form and the page patterns; The keys reply and pages of the table names; ListWorlds gives the page form of a world |
| The new entry `tab-send <text>` sends the text to the persons of the tab that shows. The client core writes the page command in the form of the world. | what-changes | The entry tab-send writes a page for the tab |
| The new entry `tab-next` shows the next tab. A click on a name in the title row shows that tab. | what-changes | The entry tab-next shows the next tab; A key or a click picks the block of a stack |
| `Seen` holds the tab that the client showed in each pane with a group. `tab-send` and `tab-next` act only on that tab. | what-changes | A command says which tab the client showed; A step of a tab needs the shown tab; The entry tab-send needs the shown tab |
| `/output-set <id> group stream`, `player` or `none` sets or removes the field, and so does `mu layout output-set --group`. | what-changes | The output-set command sets the group; The flag group of mu layout output-set takes the value of the command; The table of an output in the API carries its group |
| The noun `tab` joins the group Blocks of the dictionary of the commands. The glossary gets the term "tab". | what-changes | The entries of a tab are in the group Blocks; task 7.1 |
| `[outputs.channels]` with `show = ["chan-*"]` and `group = "stream"` gives one tab for each channel that speaks. | what-changes | A group by stream gives a tab for each stream |
| `[outputs.pages]` with `show = ["pages"]` and `group = "player"` gives one tab for each person who pages you or gets a page from you. | what-changes | A group by player gives a tab for each set of other persons; An event of a page names its other persons |
| No edit of the layout makes a tab or removes one. | what-changes | An output can group its lines in tabs; A tab lasts until the layout on the screen changes |
| A page to several characters has one tab for that set of characters. Its name joins the names with `+`, such as `Bob+Jo Ann`. | what-changes | A group by player gives a tab for each set of other persons |
| In an output with `worlds`, a tab belongs to one world. Its name starts with the character part of the world id, such as `aria:Bob` or `aria:chan-public`. A reply goes to the world of the tab. | what-changes | A tab of an output with worlds belongs to one world; The entry tab-send writes a page for the tab |
| A pose in a page needs nothing new. `/tab-send :waves` sends a page that holds `:waves`. | what-changes | The entry tab-send writes a page for the tab; The page patterns of the built-in types find both sides of a page |
| A tab shows the lines of the game, also the echo of a page that the player sends. The client adds no line of its own. | what-changes | A group by player gives a tab for each set of other persons; The entry tab-send writes a page for the tab |
| `pane-next` still steps the blocks of a stack and never a tab. `tab-next` has the default key `leader t n`, and it steps the tabs of the first pane with a group in the order of the plan. | what-changes | A key or a click picks the block of a stack; The entry tab-next shows the next tab; The default sequences of the panes |
| `tab-send` goes to the one pane with `group = "player"`. With two such panes on the screen, it is refused with a reason that names them. | what-changes | The entry tab-send writes a page for the tab; The entry tab-send refuses with a reason |
| With the tab `all` in front, with no pane of `group = "player"`, or for a world whose type sets no page form, `tab-send` is refused with a reason. The text stays in the editor. | what-changes | The entry tab-send refuses with a reason |
| If the layout on the screen or the tab in front changed after the client drew it, `tab-next` does nothing, and `tab-send` sends nothing and gives a warning. | what-changes | A step of a tab needs the shown tab; The entry tab-send needs the shown tab |
| A table with a `group` other than `stream` and `player` makes its layout bad. | what-changes | A bad group makes its layout bad |
| An output with no `group` does not change. | what-changes | An output can group its lines in tabs |
| A pane keeps at most 32 tabs beside `all`. A line for one more tab shows only in `all`. | what-changes | A pane keeps at most 32 tabs |
| A tab stays until the client stops or the layout on the screen changes. At the next start, the lines of the journal make the tabs again. | what-changes | A tab lasts until the layout on the screen changes |
| A whisper keeps its place in the log, and a tab of a person holds only pages. | what-changes | A group by player gives a tab for each set of other persons; An event of a page names its other persons |
| `mu world match <world> --pages --config <dir>` prints the other persons of each line that `names.pages` finds, joined by `+`, then a TAB and the line, so a player can check a pattern. | what-changes | mu world match --pages shows the other persons of each line |
| An old layout file and an old world file load as they are, so the change has no step of `mu migrate`. | what-changes | An output can group its lines in tabs; A bad page form or page pattern is an error |
| An older client ignores `group` and shows one log. A newer client on an older server gets no `page_names` and no `reply_form`, so it makes no tab of a person and refuses `tab-send`. | what-changes | The table of an output in the API carries its group; ListWorlds gives the page form of a world; The entry tab-send refuses with a reason |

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
| 1 | plan | pass | 217c0f82fd568dd1cc858ac50d77bd97d185a255 | 0ed2da0b871ed64ba1d28dbaf34f7f728ecfa5d2aac551f7496929d7790b7bdd | 534d21d17aa8 | changes-requested | 14 | 0 | 0 | 0 |  |
| 2 | plan | check | ed603adf2a52b234ae5dcd61aad39104f6de7801 | 3105ba5b4223565549730c96de1d32e6a4d488c6a7b6f993a055c3203cbf59df | 9cb7efd1359e | approve | 0 | 0 | 0 | 0 |  |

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
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-layout/spec.md","Scenario: One text pane with a group"],"**THEN** the first row of the pane shows `[main] \| [all]`"] | fixed | ed603adf2a52b234ae5dcd61aad39104f6de7801 | 1 |  | severity? should-fix 0.71 | D8 changes only the cells of the title row, but whether a pane has a title row is decided in solve of mu-config, which gives none to a lone output, so the scenario One text pane with a group gets no title row. |
| R-2 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-model/spec.md","Scenario: The tab all"],"**THEN** a warning line contains `all`, the server records no player event, and the editor holds `/tab-send hi`"] | fixed | ed603adf2a52b234ae5dcd61aad39104f6de7801 | 1 |  |  | D7 gives the refusals of tab-send only as warnings of the run of the command, but State::send answers Sent::Taken after perform, so the editor is cleared and the scenarios that keep /tab-send hi in the editor fail. |
| R-3 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-layout/spec.md","Requirement: A tab of an output with worlds belongs to one world"],"A notice of the client SHALL key no tab."] | fixed | ed603adf2a52b234ae5dcd61aad39104f6de7801 | 1 |  |  | pap-3: No decision produces the rule that a notice of the client keys no tab: notices go through the same route as game lines, and D5 keys a stream tab from each shown stream of a line with no exception.; ped-5: The rule that a notice of the client keys no tab has no enforcement point in D5, and no task tests it, although add_line sends each notice through the same route that D5 extends with the keys of the tabs. |
| R-4 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D3: The server finds the other persons of a page"],"`mu world match --pages` uses the same `NameFinder::line`"] | fixed | ed603adf2a52b234ae5dcd61aad39104f6de7801 | 1 |  |  | D3 has mu world match --pages use NameFinder::line, but the own-name filter is in NameFinder::event, and line prints the own character, so --pages would print Aria in the scenario Aliases and marks. |
| R-5 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D5: The tabs in the core"],"When `LayoutSet::stamp` gives a new layout id, the core drops each `Tabs` and its panes."] | fixed | ed603adf2a52b234ae5dcd61aad39104f6de7801 | 1 |  |  | D5 drops the tabs when LayoutSet::stamp gives a new id, but stamp runs only at a snapshot or a command check, so lines that arrive between a layout change and the next snapshot make tabs that the snapshot then drops, such as journal lines at the start of a client. |
| R-6 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/client-model/spec.md","Requirement: The entry tab-send refuses with a reason"],"THEN the core SHALL send nothing and give a warning that names the reason, and the text SHALL stay in the editor."] | fixed | ed603adf2a52b234ae5dcd61aad39104f6de7801 | 1 |  | severity? blocker 0.64 | The refusals of tab-send for the tab all, no pane, two panes and no page form run inside perform, which returns nothing, so State::send answers Sent::Taken and the editor is cleared; the design names Sent::Refused only for the shown-tab mismatch. |
| R-7 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D6: The shown tab in Seen"],"and then the same tab in front of each pane that `Seen` names."] | fixed | ed603adf2a52b234ae5dcd61aad39104f6de7801 | 1 |  |  | I3 checks the tab only for each pane that Seen names, so a Seen taken before the group pane had a line (panes are made lazily) names no tab of it and passes; tab-next and tab-send then act on a tab the client never drew. |
| R-8 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"I6: Page names are never in the journal. Enforced: `crates/mu-core/src/player_names.rs`. Test: `page_names_after_a_restart` in `crates/mu-cli/tests/worlds.rs`."] | fixed | ed603adf2a52b234ae5dcd61aad39104f6de7801 | 1 |  | severity? suggestion 0.62 | The test named for I6 (page names never in the journal) checks that page names come back after a restart, which also holds if the server stored them; no planned test changes names.pages between the write and the read. |
| R-9 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/client-layout/spec.md","Requirement: A pane keeps at most 32 tabs"],"THEN the line SHALL show only in the tab `all` and in the tabs of its other keys that exist."] | fixed | ed603adf2a52b234ae5dcd61aad39104f6de7801 | 1 |  |  | The 32-tab limit is tested only with a line of one new key; no test sends a line with one existing tab and one new key at the limit, the case that the requirement names. |
| R-10 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/client-commands/spec.md","Scenario: The help lists the entries of a tab"],"**THEN** `tab-next` and `tab-send` show under the heading `Blocks`"] | fixed | ed603adf2a52b234ae5dcd61aad39104f6de7801 | 1 |  | severity? suggestion 0.66 | The scenario of the help (F1 on 120 by 200) is covered by a test in crates/mu-tui/tests/keymap.rs, which reads the registry and cannot press F1 or draw; the help drawing tests are in crates/mu-tui/tests/app.rs. |
| R-11 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/client-layout/spec.md","Scenario: A line of two shown streams"],"**THEN** the tab `main` and the tab `chan-public` each hold the line one time, and the tab `all` holds it one time"] | fixed | ed603adf2a52b234ae5dcd61aad39104f6de7801 | 1 |  |  | No planned test asserts the count in the scenario A line of two shown streams: I1 and its property test state membership only, so a line pushed twice to all or to a tab passes. |
| R-12 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/player-names/spec.md","Requirement: An event of a page names its other persons"],"the server SHALL try the `names.pages` of its world in order, on the same text as `names.patterns`, and the first pattern that matches SHALL decide."] | fixed | ed603adf2a52b234ae5dcd61aad39104f6de7801 | 1 |  |  | The ordering rule that the first page pattern that matches decides has no test with two patterns that both match one line; the planned unit tests cover the guard, the groups and the case. |
| R-13 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["tasks.md","3. The page form and the page names in mu-core"],"for 1 to 8 good names, with and without a space, the text of `write` after the page command gives the same names to `NameList::parse`"] | fixed | ed603adf2a52b234ae5dcd61aad39104f6de7801 | 1 |  |  | The property test of I5 checks only the names that NameList::parse reads back, so a write that substitutes {names} inside the text, or drops part of the text, still passes. |
| R-14 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D4: The API"],"An absent message keeps the field, unspecified removes it, and any other value sets it, as `PatternList` does for `show`."] | fixed | ed603adf2a52b234ae5dcd61aad39104f6de7801 | 1 |  | severity? should-fix 0.72 | An OutputGroup number that this build does not know (a value of a newer side) in OutputTable.group or GroupChange has no stated mapping; D4 says any non-unspecified value sets the field, and Not covered does not list it. |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/output-groups/.openspec.yaml | 483945e4f207ee1a301614977317894baf365807 |  |
| openspec/changes/output-groups/clarify.md | aceacfbd0c371015c803fa5dbca8f3aab193ea1d |  |
| openspec/changes/output-groups/design.md | 6abdbeecf78fcae5de6f7b6e1d315597ee75b2bb |  |
| openspec/changes/output-groups/explore.md | cafdf1ffe1e04901fca4a94c8e6f072c7368a112 |  |
| openspec/changes/output-groups/proposal.md | d391b70a65b8c83e4b01f207495a4b71703751d9 |  |
| openspec/changes/output-groups/specs/client-commands/spec.md | 209601548e5d5eb0f35e7ff55849c5856985becb |  |
| openspec/changes/output-groups/specs/client-layout/spec.md | 97ebb3b1710f1c4c5a9d3d93044723bf8118ecf0 |  |
| openspec/changes/output-groups/specs/client-model/spec.md | 5307ee2b7f21c255696730e73c45aebb2b6f5104 |  |
| openspec/changes/output-groups/specs/config-store/spec.md | 159d39f3041069fe4527060ac79f92fcc7dcffaa |  |
| openspec/changes/output-groups/specs/key-sequences/spec.md | 7ebaaf95fe9e98b65f8858a05b16bfca980f6c36 |  |
| openspec/changes/output-groups/specs/layout-editing/spec.md | 34f1b6dce1d23d9d4b8efa88a5c22ee0675f881a |  |
| openspec/changes/output-groups/specs/player-names/spec.md | f2f149e28e9f357ebabba2e68e39562fb89fcc06 |  |
| openspec/changes/output-groups/specs/world-config/spec.md | f48685f5fbfa378c62fd435d806a7710490c9a20 |  |
| openspec/changes/output-groups/tasks.md | sha256:b76a962155d1d59a8fdaeebfa8cab1619b0f53bd461156b9502bd340f3d5a631 |  |
