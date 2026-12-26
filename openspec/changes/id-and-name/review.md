---
verdict: approve
phase: plan
reviewed_at: 2026-12-26T21:14:28+00:00
head: 26b8661d97298c1e26c486d4d29cb6374bd4e8d3
round: 2
next_id: 23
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
| One rule, in the glossary - an id comes from the system and never changes. A name comes from a person and can change. | goal | task 3.1; task 3.2 |
| The words follow the rule. A world and a block have a name. | goal | mu says name for a name that a person chose; Each block has a stable name; The name of a world names one character on one game; task 3.1 |
| The glossary, the guides and the decision pages say "name" where they say "id" for a chosen name today | goal | task 3.1; task 3.3; task 3.4; task 3.6 |
| The help, the notices and the errors say "name" where they say "id" for a chosen name today | goal | mu says name for a name that a person chose |
| The specs say "name" where they say "id" for a chosen name today | goal | One registry names each entry; The blocks of the screen; An output shows the lines of its name; At most one output is the main output; A layout can hold several editors; Each block has a stable name; A bad sentence makes its layout bad; A plan that mu writes again gives the same screen; The client draws dividers and title rows; The tab label; The fields of a tab label; The client draws the layout of the current world; An output can show the streams of a set of worlds; A line in an output of a set of worlds names its owner; A world sends a line by its own layout; Block names and stream names are lower case; A place changes no table; An output shows the streams of its table; The guide of the layouts describes the tables; The tables of a layout are checked; A bad list of worlds is refused; A pane with a group shows its tabs in the title row; A tab of an output with worlds belongs to one world; A renamed block joins a shared pane; A snapshot names the pane of a world; A change of the layout needs the shown layout; The completion menu sits on the editor; The statusline shows two lists of segments; The segments of the statusline; Completion offers names and then values; The layout files; SaveLayout with a key sets the entry of a world; The world layouts table names a layout for a world; A bad world layouts entry; EditLayout of a built-in layout can name a world; UseLayout can set the layout of one world; A reload prints each change of a world; The server passes the renames of a save; mu layout block-rename renames a block; A renamed world keeps its positions; The argument step asks for the argument; One sequence for all worlds; Each event of the file is chained by a hash; Each world of the file has a world key; The journal gives the history of a world a new name; An event line holds each field of the event; A restore refuses a backup that does not check; A restore reads a backup of the version 1; The server moves an older journal file to the current format; A move that loses another event fails; The block commands hide and resize a block; The plan commands show and edit the lines; A key or a click picks the block of a stack; The output-set command changes the table of an output; The output-set command takes a list of worlds; The output-set command sets the group; The last row of arrange mode names the state and its keys; The block-rename command renames a block; A bad or taken name renames nothing; Arrange mode sets what a pane shows; A rule is a match part and actions; The fields of a rule are checked at the load; A stream name follows the rule of a block name; A name with a dot needs quotes; The rules run from the character to the built-in type; A rule with stop ends the check; A search reads one world or each world; The scripts run from the character to the built-in type; A call has a step limit; A script writes to the log through mu.log; Each built-in type holds its command scripts; A layer turns a command script off or replaces it; A reconnect names its world in a pane of many worlds; The own character gives no name; The top row of the frame names the world, the kinds and the time; The review step names what goes to the game; The top row is the tabs block; The tab of a world marks unseen news; The choice of a pane for the scroll keys ends; Each character file makes one world; Rules and scripts accumulate; Show names the source of each value; The server holds the configured worlds; A script is a file in the directory of its layer; A Lua file with no layer is an error; Show lists the scripts of a world in their run order; A built-in type holds scripts; Rules and scripts have separate names; Disable names rules and scripts apart; The global layer disables what a built-in type holds; Show lists the rules of a world in the order of the check; The line rules of the built-in types; mu world add writes a new world; mu world remove deletes the character file; An add checks the world before it writes; An add refuses a world that exists; A remove refuses a world that it cannot remove; An add or a remove of a world that the engine still has; A remove of a world that waits for its disconnect; mu world password-set stores a new password; The server knows the items that it made; The import makes one world for each character; The import changes no world that exists; A filter chooses the worlds by their name; A match that fails takes no world; mu world rename gives a world a new name; A rename keeps the history of the world; A rename refuses a world that it cannot move; A rename refuses a name that it cannot take; A rename refuses a name that the journal knows; A rename that the server cannot finish exits with status 1; The rename verb follows the rules of the world verbs; The name of a world names one character on one game; The fake world stands in for a game; ListWorlds gives the state of each world; A reload leaves a fake world alone |
| The rule gets one home. An id comes from the system and never changes. A name comes from a person, and the person can change it. The glossary gets the entries "id" and "name", and a new decision page, "Ids and names", holds the rule, the form of an id and the reasons. | what-changes | task 3.1; task 3.2 |
| Each help text, notice and error of mu says "name" for the name of a world, of a block, of a line rule and of a script. `design.md` lists each text with its new words. | what-changes | mu says name for a name that a person chose |
| The specs say "name" for these four names. 116 requirements in 26 capabilities change their words, and 12 of them get a new title. No requirement changes what mu does. | what-changes | One registry names each entry; Each block has a stable name; An output shows the lines of its name; Block names and stream names are lower case; The journal gives the history of a world a new name; A stream name follows the rule of a block name; A name with a dot needs quotes; Rules and scripts have separate names; A filter chooses the worlds by their name; mu world rename gives a world a new name; A rename refuses a name that it cannot take; A rename refuses a name that the journal knows; The name of a world names one character on one game |
| The docs pages say "name" for these four names: the glossary, the guides, the start pages, the pages for other clients, one architecture page and six decision pages. | what-changes | task 3.1; task 3.3; task 3.4; task 3.5; task 3.6 |
| A placeholder for a chosen name is `<world>`, `<block>` or `<name>`, and no longer `<id>`. | what-changes | mu says name for a name that a person chose; A reload prints each change of a world; mu layout block-rename renames a block; The block commands hide and resize a block; The output-set command changes the table of an output; The block-rename command renames a block; Show names the source of each value; The fake world stands in for a game; A script is a file in the directory of its layer; An output shows the streams of its table |
| A new capability, `ids-and-names`, holds the requirement that the texts of mu follow the rule. The later changes of #883 add the id of a world, of a device and of a block to it. | what-changes | mu says name for a name that a person chose |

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
| 1 | plan | pass | b4f98940a5d97c337363f34f99fae531fbef42d4 | 94c7a96c9389dc5dbdf0b59c54684fba2b7e92ef4029b6ecf9b13372d1a1dfbe | e1c182389909 | changes-requested | 22 | 0 | 0 | 0 |  |
| 2 | plan | check | 26b8661d97298c1e26c486d4d29cb6374bd4e8d3 | 10234c459f99fd2e42e79c66bf7dc852a3a7108bb709c1229935bf7a8d3e8a2d | 8839d29345ed | approve | 0 | 0 | 0 | 0 |  |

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
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/ids-and-names/spec.md","Scenario: A block command with no argument"],"a notice holds `/block-rename needs the name of a block and a new name`"] | fixed | 8e5d3988ff9f6100c29d9102d8dd8893b8a98319 | 1 |  | severity? should-fix 0.82 | The scenario runs /block-rename with no argument, but the arity check then answers `/block-rename needs a block name`. The text of the THEN shows only for one argument with no second word. |
| R-2 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/ids-and-names/spec.md","Requirement: mu says name for a name that a person chose"],"Such a text SHALL NOT say `id` for one of these names."] | fixed | 8e5d3988ff9f6100c29d9102d8dd8893b8a98319 | 1 |  | severity? should-fix 0.73 | pap-2: The help of ten verbs still prints `<ID>` for the name of a world or a block. clap makes the value name from the field `id`, and D5 changes only the doc comments. The search of task 4.1 does not find it.; ped-1: The error for a Lua file in no layer directory prints `<id>` four times for the name of a script. The table of D5 does not list it, and the pattern of task 4.1 does not find it. |
| R-3 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D5: Each text of mu that says \\"id\\" for a name gets new words"],"{new}: the journal holds the history of an earlier world with this name, so no \\u2026"] | fixed | 8e5d3988ff9f6100c29d9102d8dd8893b8a98319 | 1 |  |  | The D5 row for the refusal of a used name cuts the text before its second `id`. The rest of the error is `world can take the id`, and the search of task 4.1 does not match that line. |
| R-4 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/world-config/spec.md","Requirement: A script is a file in the directory of its layer"],"SHALL be the files `scripts/types/<name>/<name>.lua`, `scripts/games/<game>/<name>.lua`"] | fixed | 8e5d3988ff9f6100c29d9102d8dd8893b8a98319 | 1 |  |  | The new text gives the script path of a user type as `<name>/<name>.lua`. One placeholder now stands for the type and for the script, so the requirement says that the two names are equal. Its own scenario has `scripts/types/rp/t.lua`. |
| R-5 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/config-store/spec.md","Requirement: The layout files"],"A layout file SHALL be `clients/layouts/<name>.toml`, where the name follows the rule of a device name."] | fixed | 8e5d3988ff9f6100c29d9102d8dd8893b8a98319 | 1 |  |  | The requirement of the layout files uses `<name>` for the layout and for the block of a table. It then says that `mine.toml` can hold only the table `[outputs.mine]`. |
| R-6 | 1 | 1 | should-fix | in-change | next-change | ["artifact",["clarify.md","Q3: Does a person see an id?"],"A thing with no name, such as a surface, shows the short form."] | fixed | 8e5d3988ff9f6100c29d9102d8dd8893b8a98319 | 1 |  |  | D7 says that mu shows a name in each place and an id only on request. The owner also decided that a thing with no name shows the short form. D7 leaves that out with no reason, and the decision page takes its text from D7. |
| R-7 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D5: Each text of mu that says \\"id\\" for a name gets new words"],"the journal holds the history of an earlier world with this name, so no \\u2026"] | fixed | 8e5d3988ff9f6100c29d9102d8dd8893b8a98319 | 1 |  |  | The row of D5 for the refused rename stops at "so no …", but the cut tail is "world can take the id". An implementer who copies the row leaves an `id` in the error, and the pattern of task 4.1 does not match that line. |
| R-8 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["tasks.md","4. The whole change"],"rg -n -i 'world ids?\\\\b\|block ids?\\\\b\|this id\\\\b\|an id\\\\b\|the id of (a\|the\|its) (world\|block\|rule\|script\|output)'"] | fixed | 8e5d3988ff9f6100c29d9102d8dd8893b8a98319 | 1 |  |  | The design relies on the search of task 4.1 as the net for texts outside D5, but its pattern misses most forms that D5 itself holds: `its id`, `the new id`, `with the id`, `has the id`, `whose id`, `take the id`, `the id {}` and `<id>`. |
| R-9 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/ids-and-names/spec.md","Scenario: The help texts of the registry"],"no help text holds the word `id`"] | fixed | 8e5d3988ff9f6100c29d9102d8dd8893b8a98319 | 1 |  |  | The planned test of I1 reads only the help text field of an entry. The help and the notices also print the word of the argument kind, which is "block id" today, so the test passes with ` <block id>` still beside `block-hide` and `block-rename`. |
| R-10 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/ids-and-names/spec.md","Requirement: mu says name for a name that a person chose"],"In each help text, each notice and each error that mu prints, mu SHALL say `name`"] | fixed | 8e5d3988ff9f6100c29d9102d8dd8893b8a98319 | 1 |  |  | The requirement covers each help text, but only `mu world rename --help` has a test. The other help of `mu world`, `mu layout` and `mu world import` holds 18 lines with the old word. D5 counts 6 places of "The id of the world" in `world.rs`, and the file has 7. |
| R-11 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["tasks.md","Tasks"],"it runs the tests that hold the requirement today"] | fixed | 8e5d3988ff9f6100c29d9102d8dd8893b8a98319 | 1 |  |  | The tasks 2.1 to 2.4 cover scenarios whose tests are in another crate than the one that the task runs. For example, task 2.4 covers the verbs `mu world add` and `mu layout block-rename` and runs only `mu-server`, so its check proves none of these scenarios. |
| R-12 | 1 | 1 | should-fix | in-change | next-change | ["artifact",["design.md","D9: The order with other work"],"A MODIFIED block replaces the whole requirement, so the change that lands second must copy the requirement from the new `main`"] | fixed | 8e5d3988ff9f6100c29d9102d8dd8893b8a98319 | 1 |  | severity? blocker 0.72 | Only task 1.1 compares the deltas with `main`, at the start of the work. A change that merges after that task and before the archive makes a MODIFIED block stale, and the archive then replaces the newer requirement. `openspec validate` does not compare the text. |
| R-13 | 1 | 1 | should-fix | in-change | next-change | ["artifact",["proposal.md","What Changes"],"The specs say \\"name\\" for these four names."] | fixed | 8e5d3988ff9f6100c29d9102d8dd8893b8a98319 | 1 |  |  | The requirement "DescribeLayout gives the panes of a layout" still says "its id" for the chosen name of a block, and its "its name" is the kind of the block. The change gives it no delta, and neither D3 nor D4 lists it as kept. |
| R-14 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D3: The words of the specs change by one table of rules"],"No requirement changes what mu does."] | fixed | 8e5d3988ff9f6100c29d9102d8dd8893b8a98319 | 1 |  |  | D3 states that no requirement changes what mu does. The new path `scripts/types/<name>/<name>.lua` uses one placeholder for the type and for the script, so it reads as a script that has the name of its type. The scenario below it uses `scripts/types/rp/t.lua`. |
| R-15 | 1 | 1 | should-fix | in-change | drift | ["artifact",["tasks.md","2. The texts of mu"],"Test the scenarios \\"A text that is no name of a world\\" and \\"The help of the rename of a world\\" in `crates/mu-cli/tests/world_rename.rs`"] | fixed | 8e5d3988ff9f6100c29d9102d8dd8893b8a98319 | 1 |  |  | Task 2.5 adds a CLI test for `world rename alpha/aria Alpha/Bryn`, but `a_bad_id_is_a_usage_error` already runs that exact command and checks exit status 2. |
| R-16 | 1 | 1 | should-fix | in-change | drift | ["artifact",["specs/ids-and-names/spec.md","Scenario: A block name that an earlier line has"],"holds the lines `editor`, `output as main above editor` and `output as main at right`"] | fixed | 8e5d3988ff9f6100c29d9102d8dd8893b8a98319 | 1 |  |  | The new test of "A block name that an earlier line has" repeats `an_id_twice`: the same three layout lines, the same `plan-show` run and `line 3`. Reuse names only the `bad_layout` helper. |
| R-17 | 1 | 1 | should-fix | in-change | drift | ["artifact",["tasks.md","2. The texts of mu"],"\\"A world that the configuration does not hold\\" and \\"A disabled rule that no built-in type holds\\" in `crates/mu-cli/tests/world_config.rs`"] | fixed | 8e5d3988ff9f6100c29d9102d8dd8893b8a98319 | 1 |  |  | The new test of "A disabled rule that no built-in type holds" repeats `a_global_disable_of_the_other_kind`, which already disables in `disable.rules` a name that no built-in rule has. |
| R-18 | 1 | 1 | should-fix | deviates-design | drift | ["path","docs/src/content/docs/decisions/surfaces.md",45] | fixed | 8e5d3988ff9f6100c29d9102d8dd8893b8a98319 | 1 |  | scope? in-change 0.81; severity? suggestion 0.70 | The new page "Ids and names" states again who gives a surface its id and how device and surface id combine, which `decisions/surfaces.md` already holds. |
| R-19 | 1 | 1 | suggestion | in-change |  | ["path","openspec/specs/config-store/spec.md",614] | fixed | 8e5d3988ff9f6100c29d9102d8dd8893b8a98319 | 1 |  | severity? should-fix 0.64 | The requirement of DescribeLayout still says `its id` for the name of a block. No delta changes it, and D3 and D4 do not list it as a text that stays. |
| R-20 | 1 | 1 | suggestion | in-change |  | ["artifact",["proposal.md","Choices that the owner notices"],"The command reference and the guides show `<world>`, `<block>` and `<name>` in place of `<id>`."] | fixed | 8e5d3988ff9f6100c29d9102d8dd8893b8a98319 | 1 |  | severity? should-fix 0.85 | The proposal says that the command reference shows `<block>`. D5 makes the word of the argument `block name`, so the entry view shows `<block name>`, and the reference must agree with the registry. |
| R-21 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D5: Each text of mu that says \\"id\\" for a name gets new words"],"The id of the world, `<game>/<character>` (6 places)"] | fixed | 8e5d3988ff9f6100c29d9102d8dd8893b8a98319 | 1 |  | severity? should-fix 0.67 | D5 counts six places of the help `The id of the world` in world.rs. The file has seven: lines 45, 52, 68, 84, 92, 100 and 112. |
| R-22 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D7: The form of an id, for the later changes"],"A name holds no upper-case letter, so a text is never both a name and an id."] | fixed | 8e5d3988ff9f6100c29d9102d8dd8893b8a98319 | 1 |  |  | D7 bases "a text is never both a name and an id" on "a name holds no upper-case letter". The name of a line rule is one of the four names of D2, and the loader checks no character of it, so `[rules.Chan]` loads. |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/id-and-name/.openspec.yaml | d995c08398f24d1dc11ad92011ddd58c2bb76d9b |  |
| openspec/changes/id-and-name/clarify.md | 1c7b2155a49dbe44893c9d77ee17b30b4ed5ead1 |  |
| openspec/changes/id-and-name/design.md | 370eb717b2ca89aec30f958c89ae98a1a7bc5b39 |  |
| openspec/changes/id-and-name/explore.md | b9d79f8ba51c1a1b6aad33ff6e64199f7ceca1cd |  |
| openspec/changes/id-and-name/proposal.md | 8afcf8ade1cab485f6190d3d5eec53ec24d711a3 |  |
| openspec/changes/id-and-name/specs/client-commands/spec.md | ecc811987e882cc317ad65dd4d946c748934d89c |  |
| openspec/changes/id-and-name/specs/client-layout/spec.md | 479041eb1b9c676b03d854e01ecfa7d202c9187d |  |
| openspec/changes/id-and-name/specs/client-model/spec.md | b5680bced2bdf163e60a993d5e3c477ebb7164da |  |
| openspec/changes/id-and-name/specs/client-overlay/spec.md | 96e2a5c1ed4ddbc628c0724fdc8b06141ae815e6 |  |
| openspec/changes/id-and-name/specs/client-statusline/spec.md | eb33e407a54e522dc703e8e27c218ce63c5b6569 |  |
| openspec/changes/id-and-name/specs/command-completion/spec.md | 9ce08f0faf1cb60ef4246c7d5575a79c1dfda581 |  |
| openspec/changes/id-and-name/specs/config-store/spec.md | 1de37350ae0cf9593f8a3515141df0a26b2adc15 |  |
| openspec/changes/id-and-name/specs/device-presence/spec.md | 47041a17bf73f857841beeee9822eb81d02fdfb9 |  |
| openspec/changes/id-and-name/specs/entry-view/spec.md | ae9435aca98dd1fcec3db15cee0190c1e95bcdbc |  |
| openspec/changes/id-and-name/specs/event-journal/spec.md | 943f305edc9a774d715e7044e3a5def0839e9cb8 |  |
| openspec/changes/id-and-name/specs/ids-and-names/spec.md | 9923202978c4635988a8b3ab843450c01fbe9863 |  |
| openspec/changes/id-and-name/specs/journal-backup/spec.md | 0b4bc91767fbc52c113c5db010f1d49347761246 |  |
| openspec/changes/id-and-name/specs/journal-migration/spec.md | 5f900183021b9a8dd5c0959aa18022d63cb08496 |  |
| openspec/changes/id-and-name/specs/layout-editing/spec.md | de041cb06e0d1217aa534318b036d34811a5c234 |  |
| openspec/changes/id-and-name/specs/line-rules/spec.md | 0f8583127fac90643584c695628c0b951cddc99d |  |
| openspec/changes/id-and-name/specs/line-search/spec.md | 9db4ec8986be19ce4d3da863a75e26a6b4359228 |  |
| openspec/changes/id-and-name/specs/lua-scripts/spec.md | 16734973914049fd5359abfb6d30f860703f779c |  |
| openspec/changes/id-and-name/specs/mux-commands/spec.md | 287902581fca84faf5be02db8b27d7d0975cf1bc |  |
| openspec/changes/id-and-name/specs/output-pane/spec.md | 280a9f3d76c72436693673dd40e00590ad0fae00 |  |
| openspec/changes/id-and-name/specs/player-names/spec.md | 2da2eae297524ef873b0cb15c67aeff3649e1908 |  |
| openspec/changes/id-and-name/specs/search-view/spec.md | 7f764d0f09077b18bcda0a8f951286a35e7f35f7 |  |
| openspec/changes/id-and-name/specs/terminal-client/spec.md | 96567796017a0efe3d8e51ae805db50d319418dc |  |
| openspec/changes/id-and-name/specs/world-config/spec.md | 5c8de7b53c799b4af48a635182c859998fcd8dd9 |  |
| openspec/changes/id-and-name/specs/world-editing/spec.md | 561de7900c7fee64bdb0d126b2c55eacb89cb9bc |  |
| openspec/changes/id-and-name/specs/world-import/spec.md | 953f82c4a25368cb39f1e5ba08c8c40961cdf2b5 |  |
| openspec/changes/id-and-name/specs/world-rename/spec.md | a81da4d6d26129c7ad98f2aabb04a8699b75e3c0 |  |
| openspec/changes/id-and-name/specs/world-sessions/spec.md | 664868d769a4f5b5edcdc7d06f8bf6becad0f8cd |  |
| openspec/changes/id-and-name/tasks.md | sha256:8133bab0d76260197137d7a3c0080056ac30fec87f5f62bc8ce21c461d4fd35a |  |
| openspec/changes/id-and-name/word-changes.txt | 95088d4fa4a5af073a79f1ef8356beebe31928af |  |
