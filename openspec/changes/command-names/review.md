---
verdict: approve
phase: plan
reviewed_at: 2026-12-20T16:12:42+00:00
head: 2bb9b49da20ec14c8e10807fa86fb5da6431deed
round: 5
next_id: 21
lenses:
  spec-lint: ok
  plan-approach: partial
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
| One grammar for every command name | goal | Each entry name follows the dictionary; One registry names each entry |
| one meaning for "focus" | goal | Switch to a world by name; Keys change the current world; One editor has the input focus; A change of the current world counts in the shown list |
| One word for a part of the screen: pane or block | goal | The blocks of the screen; Each block has a stable id; Blocks can share a pane as a stack; The block-place command puts a block on the screen; The block commands hide and resize a block |
| A table of each old name and its new name, for every client command | goal | The step command-names rewrites old entry names; An old entry name is an unknown command |
| Key bindings in the config store name commands. A rename keeps them working, through aliases or a migration (rule: stored data from 0.1.0 on ships a migration) | goal | A layer with an old entry name is in an old form; The step command-names rewrites old entry names |
| The help groups follow the new names | goal | Each entry has one group; Help opens the entry view in the help layout |
| The mu command-line verbs are in scope, with no backward-compatibility aliases, as a breaking change | goal | The verbs of mu layout and mu world take the names of the client commands; mu world password-set stores a new password |
| **BREAKING** Every client command follows one rule: the noun first, then the verb, as `<noun>-<verb>[-<detail>]`. Each noun belongs to one help group, and an entry is in the group of its noun. | what-changes | Each entry name follows the dictionary; Each entry has one group; One registry names each entry; Each front end runs an entry the same way; A line that starts with a slash is a command; Two slashes send one slash; A bad command keeps its text; Connect and disconnect a world by command; Quit by the command client-quit; The keys table binds a key to an entry; The echo field sets the echo line; A bad binding makes its layer bad; The table keys.modal binds the keys of a modal; A bad binding of a modal key makes its layer bad; The keys table holds the panes context; The table keys.arrange binds the keys of arrange mode; A bad binding of an arrange key makes its layer bad; A wheel name binds a step of the mouse wheel; The guide lists the default keys of each context; A key of the keys table can be a key sequence; A bad key sequence makes its layer bad; A key is not both a binding and the start of a sequence; An output shows the lines of its id; One output is the main output; A line stays in the output where it arrived; A layout can hold several editors; A layout is a plan of numbered lines; A line can name several anchors; The size of a block; The editor grows with its text; Editors side by side take the same rows; A bad sentence makes its layout bad; The built-in layouts; A bad list of patterns is refused; A line shows in each output that matches it; A stream with no output gets one notice; A layout always keeps main and the notices; An output can show the streams of all worlds; A line in an output of all worlds names its owner; A world sends a line by its own layout; Ids and stream names are lower case; Below the minimum only quit acts; A small screen shows the hint of a quit; A quiet stream gets no notice; A place changes no table; A layout has a list of quiet streams; An output shows the streams of its table; A table omits the lines of a stream; The tables of a layout are checked; A snapshot gives the present state; A client adds its own commands; The alert and the layout have an id; A command says what the client showed; A change of the layout needs the shown layout; The level follows the cause; Each kind of line has a leader and a style; An empty leader shows the text alone; No line has the mark of a notice; A reply shows only in the notices output; An info notice shows in the statusline; A warning or an error shows in the alert bar; The alert bar and the statusline notice belong to a world; The alert bar keeps one notice for each world; A modal draws over the panes and moves none; A modal scrolls its lines; A modal has its own key context; A modal takes the mouse while it is open; The completion menu sits on the editor; The completion menu needs room above the editor; The completion menu has its own key context; The segments of the statusline; The times count each second; The statusline shows the next keys of a waiting sequence; Each part of the chrome has a style; The leader of a part; The entry view parts have a style; The built-in styles of the entry view parts; The built-in styles of the row parts; Completion offers names and then values; The ghost text shows the best match; No ghost text outside a command; A whole name shows its argument and description; Completion-accept accepts the best match; Tab outside a command keeps its old effect; Completion-next cycles the ghost text; The completion menu lists the matches; Typing in the menu edits the command; The completion entries; A name list is the part of a line that takes names; Completion offers the names that start with the word; The ghost text shows a name; Completion-accept puts a name in the list; The server checks every client layer at start; Client layers merge from global to device; mu config show prints one client configuration; An attached client gets a new configuration; EditLayout refuses what it cannot save; EditLayout of a built-in layout can name a world; An edit starts from the file; An edit replaces another layout only on request; Palette opens the entry view in the palette layout; A row shows the entry, its keys and its description; A row of the palette has no keys; The detail area shows the selected entry; The detail area follows the step and the size; The keys of an entry come from the keymaps in use; Backspace and a paste edit the filter; The filter ranks the entries that match; The view marks the match; The move entries move the selection; Enter runs the selected entry; The argument step asks for the argument; Enter in the argument step runs the entry; The view keeps its size while the filter changes; The parts of a row have their styles; The page of an entry shows its full help; The labels and the hint of the page; The page leaves to the list; Help and commands on the page; The keys of an entry show its key sequences; A name that is nearer to the filter ranks first; Ctrl+R opens the history search; The text of the editor starts the search; The newest text is at the bottom; Typed text narrows the list; The best match is at the bottom; Case and accents in the match; The match covers the whole text; Each text takes one row; The keys move the selection; Enter starts a walk at the text; Esc keeps the editor; The search sits on the editor; The search goes below the editor; The search needs room next to the editor; The search follows its world; The core records each typed text; RecordTyped writes a typed event; A sequence waits for its next key; The plan commands show and edit the lines; A change keeps the other lines of the plan; A drag of a divider resizes two panes; Arrange mode marks each block; Arrange mode moves a block with three keys; Arrange mode adds, hides and resizes; Each finished change saves the layout; A new configuration ends an edit of the layout; A failed save puts the layout of the server back; The layout commands choose and name a layout; The name of a layout saved from a built-in layout; A drag of a rule of rows resizes two panes; The default keys of arrange mode; The output-set command changes the table of an output; The quiet-set command changes the quiet streams; A change of an older layout is not saved; A new layout with a taken name waits for a confirmation; The same save again replaces the layout; A choice that fails changes nothing on the screen; The saves of one client go in their order; An internal stream belongs to mu; A text of a paced send is no command and no history; A typed text waits for the end of a paced send; The own character gives no name; The client keeps the names of each world; The words of a known name are one name; The client can ask for the list again; The entry search-open opens the search view; The search text has a limit; A key cycles the kinds of line; The top row of the frame names the world, the kinds and the time; The kinds and the finds have modal entries; The entry search-quote-open opens the search view on the IC lines; A key starts a range and keeps it; A quote holds at most 1000 marked lines; A key opens the review step; Enter in the review step sends the quote; The marks have modal entries; The screen has three parts; Ctrl+C quits the client only; Keys and the mouse scroll the pane; Alt+Enter sends each line as a command; A refusal changes only its world; Alt+R joins the lines in place; Alt+R on a world that no list held; Each world keeps an input history; Up and Down walk the history; Each world keeps its own editor; Alt and a digit switch to a world; The echo line shows each line of a pose; A hint with no world; The first press of a quit shows a hint; The echo of a send is in the stream sent; The echo of an anti-idle line; Only quit acts during a catch-up; The client reads its input during a catch-up; The first send after dropped text is held; The match gives the characters that the words took; The server knows the items that it made |
| **BREAKING** "Focus" means only where the keys go. A change of the world in play is `world-*`. Prose names that world "the current world". | what-changes | Switch to a world by name; Keys change the current world; One editor has the input focus; The client draws the layout of the current world; A text runs a command or goes to the current world; A change of the current world counts in the shown list; No current world; Enter sends the input to the current world; The entry editor-send-stop ends the paced send of the current world |
| **BREAKING** "Block" and "pane" keep the meanings of the layout model. A block is a thing that a line of a layout places, with an id. A pane is the rectangle that shows one block or a stack of blocks. A command that acts on a block by its id says `block-`, and a command that acts on a pane says `pane-`. | what-changes | The blocks of the screen; Each block has a stable id; Blocks can share a pane as a stack; The block-place command puts a block on the screen; The block commands hide and resize a block; DescribeLayout gives the panes of a layout |
| **BREAKING** The `mu layout` and `mu world` verbs that do the act of a client command take the name of that command, without the noun that the verb group already names: `mu layout block-hide` for `/block-hide`. Old verbs get no alias. | what-changes | The verbs of mu layout and mu world take the names of the client commands; mu world password-set stores a new password; mu layout prints layouts; EditLayout changes one line of a layout; DescribeLayout gives the panes of a layout |
| The help groups become Editor, Completion, History, Scroll, Search, Worlds, Blocks, Layouts, Arrange, Modal and Client, in that order. The group Focus goes away, Completion and Search are new, and the group Panes becomes Blocks. | what-changes | Each entry has one group; Help opens the entry view in the help layout |
| The entries `ignore` and `search-worlds` go away. A binding `none` keeps a key that does nothing. | what-changes | The keys table binds a key to an entry; The step command-names rewrites old entry names; An old entry name is an unknown command |
| `layout-here` splits into `layout-use-world <name>` and `layout-forget`, to match `mu layout use --world` and `mu layout forget`. | what-changes | The layout-use-world and layout-forget commands set the layout of one world |
| The default leader sequences follow the nouns: `leader w n` and `leader w p` change the world, `leader e n` moves the keys to the next editor, and `leader e s` stops a paced send. | what-changes | The default sequences of the panes; The entry leader-start starts a leader sequence |
| A dictionary of the commands in code lists the nouns of each help group and the verbs. A test checks each entry name against it, so a name that breaks the rule fails the build. | what-changes | Each entry name follows the dictionary |
| The docs get the taxonomy: a decision page "Command names" with the reasons and a part of questions and answers, a reference page "Commands" with the grammar, the dictionary and every command by group with its argument, key contexts and default keys, and a glossary page with the terms of the commands (current world, focus, block, pane, stack, plan, layout, output, stream). The client guide links to the reference. | what-changes | task 6.1; task 6.2; task 6.3 |
| `openspec/config.yaml` gets a rule for the proposal and a rule for the tasks: a change that adds, renames or removes a command or a verb, or adds a noun, a verb or a concept, names the docs pages that it changes, and adds tasks that update and review them. | what-changes | none |
| The LikeC4 model rewords the descriptions that say "the world in focus" or "the focus" for the world in play. No element or view changes. No Archify diagram names a command. | what-changes | none |
| One configuration migration step, `command-names`, in the list of doctor (#256), rewrites each old entry name in the values of `[keys]`, `[keys.modal]`, `[keys.completion]` and `[keys.arrange]` of each client layer. It writes `none` for `ignore` and `search-worlds`. | what-changes | A layer with an old entry name is in an old form; The step command-names rewrites old entry names |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

## Repeats

None.

## Accepted

| id | severity | disposition | reason | ticket |
|---|---|---|---|---|
| R-17 | should-fix | deferred | Decide logs these rows: none of them changes the behaviour or meets a requirement of the change | https://github.com/seanb4t/mu-portal/issues/695 |
| R-18 | should-fix | deferred | Decide logs these rows: none of them changes the behaviour or meets a requirement of the change | https://github.com/seanb4t/mu-portal/issues/695 |

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 9aebb76c20ef88e13ebffed0e58e4345e480d759 | de0f010b681890b54030818c4c618ab0d81d7e3ca2dc39f40b9ac55c27514930 | 24e2bdfbd371 | changes-requested | 20 | 0 | 0 | 0 |  |
| 2 | plan | check | 40c3da3393f5a736b2eb0c861954efff4d51d93a | badab5a3d343cbc6b49eea190ad799a38e5894c3716724027f442293a7450c28 | 95eeb23ce87b | approve | 0 | 0 | 0 | 0 |  |
| 3 | plan | check | 6c0850bd3d14fb1f8c2a10164be66b86978dd909 | b6897f162e14e8fa0156f84b0d1b4900825c51954f16f4b28316cae0c3565d69 | e4a5603ef06a | approve | 0 | 0 | 0 | 0 |  |
| 4 | plan | check | 3be1a670c69e96137529a4a8b6c2008ee9168a3d | 6190f22b0c8aece2eb5840b3bd401fcd6218107e9a8b3c3bce5a2a3b677ebd76 | d691be2ea577 | approve | 0 | 0 | 0 | 0 |  |
| 5 | plan | check | 2bb9b49da20ec14c8e10807fa86fb5da6431deed | d642c426d1b27c7f409ee3a9190a9bccfd415789bd1c1d74ee558efa656d050c | 1411f761124f | approve | 0 | 0 | 0 | 0 |  |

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
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-commands/spec.md","Requirement: Each entry name follows the dictionary"],"Each noun SHALL belong to one group."] | fixed | fb5b9ecc1b6d5f7c8ab20b80a096830615b9b821 | 1 |  |  | pap-1: The table puts arrange-start in Layouts while every other arrange-* entry is in Arrange, so the noun arrange belongs to two groups and the dictionary check of D2 must fail on the shipped registry.; ped-1: The noun `arrange` belongs to two groups in the planned table: `arrange-start` is in Layouts and every other `arrange-*` entry is in Arrange, so the planned I1 check refuses the planned registry. |
| R-2 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/key-sequences/spec.md","Scenario: The leader from the palette"],"the user opens the palette, runs `leader`, and presses F and N"] | fixed | fb5b9ecc1b6d5f7c8ab20b80a096830615b9b821 | 1 |  |  | Three key-sequences scenarios still need the default leader f n, which D7 drops, and they contradict the scenario The old focus letter does nothing of the same delta. |
| R-3 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/entry-view/spec.md","Scenario: A default sequence"],"the row of `world-next` holds `alt+right, alt+down, ctrl+g f n`"] | fixed | fb5b9ecc1b6d5f7c8ab20b80a096830615b9b821 | 1 |  | severity? should-fix 0.65 | The entry-view scenario A default sequence expects ctrl+g f n on world-next, a sequence that D7 removes from the defaults; the requirement text still names the entry leader. |
| R-4 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-statusline/spec.md","Scenario: The hint after the leader"],"starts with `leader: f Focus w Worlds p Panes l Layouts s Scroll h help c commands`"] | fixed | fb5b9ecc1b6d5f7c8ab20b80a096830615b9b821 | 1 |  |  | The statusline hint after the leader still lists f Focus and p Panes and the entries help and commands, which D4 and D7 remove, so the THEN cannot hold after the change. |
| R-5 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/entry-view/spec.md","Scenario: /help opens the help layout"],"a later row of it starts with `connect [world]`"] | fixed | fb5b9ecc1b6d5f7c8ab20b80a096830615b9b821 | 1 |  |  | The entry-view delta keeps old entry names and the old count of groups in scenarios that D8 says are renamed, so their THEN steps cannot hold with the new registry, and task 5.11 writes tests from them. |
| R-6 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-config/spec.md","Scenario: An entry that needs an argument"],"stderr contains `clients/global.toml`, `alt+f` and `focus`"] | fixed | fb5b9ecc1b6d5f7c8ab20b80a096830615b9b821 | 1 |  | severity? should-fix 0.70 | The client-config and layout-editing deltas still name the removed entries quit, help, commands and leader, and one scenario expects focus in a notice that names world-switch. |
| R-7 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-config/spec.md","Requirement: The step command-names rewrites old entry names"],"SHALL replace each old name with its new name from the table of the change"] | fixed | fb5b9ecc1b6d5f7c8ab20b80a096830615b9b821 | 1 |  |  | The table gives layout-here two new names, but D1 says each old name has exactly one; a key may bind layout-here today, and if the step writes layout-use-world the layer stays bad. |
| R-8 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"The LikeC4 model rewords the descriptions that say \\"the world in focus\\" or \\"the focus\\" for the world in play."] | fixed | fb5b9ecc1b6d5f7c8ab20b80a096830615b9b821 | 1 |  |  | The LikeC4 rewording is a document item, but task 6.5 verifies it with mise run check, not a read check, and no requirement carries it. |
| R-9 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"`openspec/config.yaml` gets a rule for the proposal and a rule for the tasks"] | fixed | fb5b9ecc1b6d5f7c8ab20b80a096830615b9b821 | 1 |  | severity? should-fix 0.77 | The rules of openspec/config.yaml are in the diff of this branch, but no requirement and no read check of tasks.md carries the item; task 6.6 only cites the rule. |
| R-10 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/layout-editing/spec.md","Scenario: The old command is unknown"],"- **THEN** the screen shows a warning line that contains `layout-here`"] | fixed | fb5b9ecc1b6d5f7c8ab20b80a096830615b9b821 | 1 |  | severity? should-fix 0.61 | Task 2.1 is the only cover of the layout-use-world requirement, and it runs only the mu-model tests. The client tests of the requirement are in mu-cli and mu-tui, and no task plans a test of the new scenario "The old command is unknown". |
| R-11 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-commands/spec.md","Scenario: A typed old name"],"- **THEN** a warning line holds `focus-2`"] | fixed | fb5b9ecc1b6d5f7c8ab20b80a096830615b9b821 | 1 |  | scope? deviates-design 0.64 | The scenarios of "An old entry name is an unknown command" are covered only by task 2.2. That task runs only the keymap test binary and plans no test that types `/focus-2` or filters the palette. |
| R-12 | 1 | 1 | blocker | in-change | wrong-behaviour | ["artifact",["specs/client-config/spec.md","Requirement: The table keys.modal binds the keys of a modal"],"It SHALL map a key to the name of a modal entry, to `help`, to `commands`, to `quit`, or to `\\"none\\"`."] | fixed | fb5b9ecc1b6d5f7c8ab20b80a096830615b9b821 | 1 |  |  | The delta still lets `[keys.modal]` bind `help`, `commands` and `quit`, and `[keys.arrange]` bind `quit`. These are old names that the old-form requirement makes bad. The rule refuses `help-toggle`, `commands-toggle` and `client-quit`, which the step writes in those tables. |
| R-13 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/key-sequences/spec.md","Scenario: The leader from the palette"],"- **WHEN** the user opens the palette, runs `leader`, and presses F and N"] | fixed | fb5b9ecc1b6d5f7c8ab20b80a096830615b9b821 | 1 |  | severity? should-fix 0.69 | Three key-sequences scenarios still press F after the leader and expect `[beta/bryn]`. D7 drops `leader f n`, and the scenario "The old focus letter does nothing" expects `[alpha/aria]` for the same keys, so task 5.14 cannot prove them. |
| R-14 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-statusline/spec.md","Scenario: The hint after the leader"],"- **THEN** the row of the statusline starts with `leader: f Focus w Worlds p Panes l Layouts s Scroll h help c commands`"] | fixed | fb5b9ecc1b6d5f7c8ab20b80a096830615b9b821 | 1 |  | severity? should-fix 0.70 | The statusline hint scenarios expect the old defaults: an `f Focus` prefix, the group `Panes`, `help`, `commands` and `arrange`. Under D7 and D4, `leader s` holds Scroll and Search entries, so its hint is `more`, and no step of task 5.7 can prove the old text. |
| R-15 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/entry-view/spec.md","Scenario: An equal name"],"- **THEN** the first row of entries starts with `focus` and a space, and the row of `world-next` is below it"] | fixed | fb5b9ecc1b6d5f7c8ab20b80a096830615b9b821 | 1 |  |  | Two entry-view scenarios name the removed entry `focus`. After the rename, no row starts with `focus` and no argument step of `focus` exists, so task 5.11 cannot prove them. |
| R-16 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-config/spec.md","Scenario: An entry that needs an argument"],"- **THEN** stderr contains `clients/global.toml`, `alt+f` and `focus`"] | fixed | fb5b9ecc1b6d5f7c8ab20b80a096830615b9b821 | 1 |  | severity? should-fix 0.80 | The scenario "An entry that needs an argument" binds `world-switch` and still expects `focus` in stderr. `check_keys` names the bound value, so stderr holds `world-switch` and the THEN fails. |
| R-17 | 1 | 1 | should-fix | in-change | next-change | ["artifact",["design.md","D2: A dictionary of nouns and verbs in code"],"Alternative: the docs page as the dictionary. A test may not read a docs page, so review alone would hold it."] | deferred | ticket: https://github.com/seanb4t/mu-portal/issues/695; reason: Decide logs these rows: none of them changes the behaviour or meets a requirement of the change |  |  |  | D2 rejects the docs page as the dictionary because a test may not read a docs page, but the keymap tests already read the client guide, so the reason does not hold. |
| R-18 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/client-config/spec.md","Scenario: None removes a default sequence"],"holds `[keys]` with `\\"leader f n\\" = \\"none\\"`"] | deferred | ticket: https://github.com/seanb4t/mu-portal/issues/695; reason: Decide logs these rows: none of them changes the behaviour or meets a requirement of the change |  |  |  | Two client-config scenarios still test the dropped default prefix `leader f`. With no default under `leader f`, "None removes a default sequence" and "A layer replaces a clashing default" pass with the removal and clash logic broken. |
| R-19 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","Invariants"],"I2: No name of `RENAMED_ENTRIES` is a name of `ENTRIES`, and each new name is a name of `ENTRIES` or `none`."] | fixed | fb5b9ecc1b6d5f7c8ab20b80a096830615b9b821 | 1 |  |  | Nothing checks that a migrated binding loads. The I2 test checks only that each new name is in the entry table. It passes `layout-here` -> `layout-use-world`, which needs an argument, and a new name whose contexts lose a table, such as `undo` in `[keys.arrange]`. The step then leaves such a layer bad. |
| R-20 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["review","lens-status"],"plan-approach partial"] | fixed | fb5b9ecc1b6d5f7c8ab20b80a096830615b9b821 | 1 |  |  | lens plan-approach reported partial, gaps: 1 |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/command-names/.openspec.yaml | c9c03e4e01748a31bc9ede501dcc68b9280cadb3 |  |
| openspec/changes/command-names/clarify.md | 0370b98b0c4f1e8a8871320c9b742be1c91af7a5 |  |
| openspec/changes/command-names/design.md | 71d11693fd884a4e26a443417b753788203129bc |  |
| openspec/changes/command-names/explore.md | 3412951925198ccc1bfa7a62776f88c680599321 |  |
| openspec/changes/command-names/proposal.md | d4d9787b2d3fe19adfc0f91ed203c197461f6d8c |  |
| openspec/changes/command-names/specs/client-commands/spec.md | f68a0d7b5ebb6fb54830a501c307f1b9c196ea4c |  |
| openspec/changes/command-names/specs/client-config/spec.md | d6e4796ae7d6589ea22c73bc45a8d630de0ff728 |  |
| openspec/changes/command-names/specs/client-layout/spec.md | 1d6c90527080881d59501d25d97b99c2433da5b4 |  |
| openspec/changes/command-names/specs/client-model/spec.md | 7210da3c43983b7a2d9386adb8c0dbd58dc8d82c |  |
| openspec/changes/command-names/specs/client-notices/spec.md | 1c63cedc8117358ea3499c490ce1c51362e17254 |  |
| openspec/changes/command-names/specs/client-overlay/spec.md | c6982be559519dbac3a96e5d0f39bf992c3695c0 |  |
| openspec/changes/command-names/specs/client-statusline/spec.md | 3dc374b13f44a444a32b3019d8f9cfaa59b1f490 |  |
| openspec/changes/command-names/specs/client-theme/spec.md | 7d28f31d6612c223c3534203dd92da6350b6eec0 |  |
| openspec/changes/command-names/specs/command-completion/spec.md | db7880f48ed6c13481fe6fa9397dcaa7d3e4d052 |  |
| openspec/changes/command-names/specs/config-store/spec.md | 220c9edb5f580189552ad3470b7842147b244f28 |  |
| openspec/changes/command-names/specs/entry-view/spec.md | 7e3b9cce23e27633dad57d25f3320046548a3f65 |  |
| openspec/changes/command-names/specs/history-search/spec.md | 223912d2c50af82da9b1daad93b8bd90031df89c |  |
| openspec/changes/command-names/specs/input-history/spec.md | 879793fd7f6f9bb1acb5298e4e2716e202594c7f |  |
| openspec/changes/command-names/specs/key-sequences/spec.md | fa261494dcebb9503f61bf901a6905ee30136b74 |  |
| openspec/changes/command-names/specs/layout-editing/spec.md | 36a5fa50a597e7beeb7be8293e12d0f73b7d4734 |  |
| openspec/changes/command-names/specs/line-rules/spec.md | fa12167a888640599ace815d5186fe3b966cdf8e |  |
| openspec/changes/command-names/specs/paced-send/spec.md | a60423ef2bf4ce3c7136c202546fa1dcb5a63e32 |  |
| openspec/changes/command-names/specs/player-names/spec.md | ad4002ddc45f77214a04938470c4b561207060a8 |  |
| openspec/changes/command-names/specs/search-view/spec.md | cb6d31b4a9b07a855dfa65af010c23ef14c44526 |  |
| openspec/changes/command-names/specs/terminal-client/spec.md | 8f310d6db77e2a2feba10cdad49fed94e3383fc4 |  |
| openspec/changes/command-names/specs/text-match/spec.md | ac5556ce6b832189ed25f145ad073543fe8713e7 |  |
| openspec/changes/command-names/specs/world-editing/spec.md | 441151d5e49513cc108dba5fffde6d92f4835a5c |  |
| openspec/changes/command-names/tasks.md | sha256:d094a8fcd3fa23ff9f4a72717f468496c6a6845de57aa2524737166ccb4f0964 |  |
