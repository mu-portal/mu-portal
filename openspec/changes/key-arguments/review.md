---
verdict: approve
phase: plan
reviewed_at: 2026-12-28T22:10:20+00:00
head: 0691db192227e4b7e153c28f617026f0530e3ddd
round: 3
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

None.

## Intent

| item | source | requirements |
|---|---|---|
| A key binding gives its entry an argument: one string with the entry, a space and the argument | goal | A binding gives its entry an argument; A wrong argument of a binding makes its layer bad |
| A key can run each entry with an argument that the entry takes, also an entry that sends a text | goal | A binding gives its entry an argument; The entries of a pane tab are in the group Blocks |
| The nine entries world-switch-1 to world-switch-9 go away, and world-switch takes a world or a place from 1 to 9 | goal | Switch to a world by name or by place; A change of the current world counts in the shown list; An old entry name is an unknown command |
| The default keys of a place move from alt+1..alt+9 to leader w 1..leader w 9 | goal | The leader, W and a digit switch to a world; The default sequences of the panes |
| tab-next and tab-send become pane-tab-next and pane-tab-send | goal | The entries of a pane tab are in the group Blocks; The entry pane-tab-next shows the next tab; The entry pane-tab-send writes a page for the tab |
| A step of mu migrate writes the new values into the client layers | goal | The step key-arguments rewrites the old values; A layer with a value of before key-arguments is in an old form |
| A client of an older build reads a layer with a new value as bad until the device gets the new build, and the change note says so | goal | none |
| The value of a binding of [keys] and of its tables is an entry, or an entry, a space and an argument | what-changes | A binding gives its entry an argument |
| A key runs each entry with an argument that the entry takes, and the cases of a bad argument make the layer bad | what-changes | A binding gives its entry an argument; A wrong argument of a binding makes its layer bad |
| world-switch takes a world or a place | what-changes | Switch to a world by name or by place; A change of the current world counts in the shown list |
| BREAKING: the nine entries world-switch-1 to world-switch-9 go away | what-changes | An old entry name is an unknown command; Each entry name follows the dictionary; Completion offers names and then values; A name that is nearer to the filter ranks first |
| BREAKING: the default keys alt+1 to alt+9 go away, and the new default keys of a place are leader w 1 to leader w 9 | what-changes | The leader, W and a digit switch to a world; The default sequences of the panes; The top row shows the first list |
| BREAKING: tab-next becomes pane-tab-next, tab-send becomes pane-tab-send, and the dictionary gets the noun pane-tab in place of tab | what-changes | The entries of a pane tab are in the group Blocks; The entry pane-tab-next shows the next tab; A command says which tab the client showed; A step of a tab needs the shown tab; The entry pane-tab-send writes a page for the tab; The entry pane-tab-send refuses with a reason; The entry pane-tab-send needs the shown tab; The default sequences of the panes; An old entry name is an unknown command |
| pane-tab-send runs from a key with a text | what-changes | A binding gives its entry an argument; The entries of a pane tab are in the group Blocks |
| A new step of mu migrate, key-arguments, writes the new value into each client layer, and the notice of an old layer names the step | what-changes | The step key-arguments rewrites the old values; A layer with a value of before key-arguments is in an old form |
| The help shows a key that carries an argument with the argument in parentheses | what-changes | The keys of an entry come from the keymaps in use |
| The hint of a waiting key sequence shows the argument after the entry | what-changes | The statusline shows the next keys of a waiting sequence |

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
| 1 | plan | pass | c4e97f58744651b402186cae6ad0bad654d77cf8 | 183693d59b04922c4fa8fc527f1b546109af3852ada571e19b634b58f0acbe44 | 160282c5be2a | changes-requested | 17 | 0 | 0 | 0 |  |
| 2 | plan | check | 2f1a69860e9cc41a1be6c4d19ef340e989473f58 | 62945ad5c7dfee402e28ff42f8c8e53aceb1159edf046c8c110f45a45fcbbc1b | e4909c94e498 | approve | 0 | 0 | 0 | 0 |  |
| 3 | plan | check | 0691db192227e4b7e153c28f617026f0530e3ddd | 09f8f8192e5f2b6a802dc8d7cd6382449ff58c74d9222e5fcfb8c4dccf7f37cf | 7750dec75f9d | approve | 0 | 0 | 0 | 0 |  |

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
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-commands/spec.md","Scenario: A place"],"the user types `/world-switch 2` and presses Enter"] | fixed | 2f1a69860e9cc41a1be6c4d19ef340e989473f58 | 1 |  |  | A typed `/world-switch 2` never reaches the place rule of D5. State::check first passes each argument of the kind World to world_arg, which refuses a text that names no world, so the command warns `no world is named 2`. |
| R-2 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",[".openspec.yaml","goal"],"new build, and the change note says so"] | fixed | 2f1a69860e9cc41a1be6c4d19ef340e989473f58 | 1 |  | severity? should-fix 0.61 | The goal asks that the change note tells of the client of an older build, and no requirement and no read check carries that part. Task 6.4 names the content, but it verifies only with the lint of the notes, which does not read the words. |
| R-3 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/entry-view/spec.md","Scenario: The default keys of a place"],"the row of `world-switch` holds `ctrl+g w 1 (1), ctrl+g w 2 (2)`"] | fixed | 2f1a69860e9cc41a1be6c4d19ef340e989473f58 | 1 |  | severity? should-fix 0.72 | The nine default keys of world-switch make its keys text 142 columns wide. The help pads the keys of every row to the widest keys text (31 columns today), so the description of every entry starts past column 170. The standing scenario "The columns of the help have their styles" wants `connect a world` visible in the help at 160 columns, so it fails, and at 80 or 120 columns no row of the help shows a description. No scenario and no line of "Not covered" says this: that line speaks only of the row that is too long. |
| R-4 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D8: The help and the hint show the argument"],"Both texts are cut at the end of their row, as today."] | fixed | 2f1a69860e9cc41a1be6c4d19ef340e989473f58 | 1 |  |  | D8 says that only the long row of the help is cut. The keys column is as wide as the longest keys text, so the nine sequences of `world-switch` (142 cells) push the description of every entry past the edge of a screen of 160 columns. The kept scenario of the help styles then fails. |
| R-5 | 1 | 1 | should-fix | in-change | next-change | ["artifact",["proposal.md","Modified Capabilities"],"the value of a binding can hold an argument, the cases that make a layer bad change"] | fixed | 2f1a69860e9cc41a1be6c4d19ef340e989473f58 | 1 |  | severity? blocker 0.62 | The proposal says that the cases of client-config that make a layer bad change, but the delta only adds requirements. The kept text still says that a binding of an entry that needs an argument makes its layer bad, so the archived spec contradicts `"f8" = "world-switch beta/bryn"`. |
| R-6 | 1 | 1 | should-fix | in-change | next-change | ["artifact",["design.md","Risks / Trade-offs"],"It modifies no requirement that this change modifies, read on 2026-12-28."] | fixed | 2f1a69860e9cc41a1be6c4d19ef340e989473f58 | 1 |  |  | The risk row cites `api-world-id` as free of conflict because it modifies no shared requirement. That change also adds one: a command that takes a world acts on the world with exactly the typed name. `world-switch 2` breaks it, and task 1.1 reads only the requirements that this change modifies. |
| R-7 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D5: `world-switch` takes a place"],"reads its argument first as a place: exactly one character from `1` to `9`"] | fixed | 2f1a69860e9cc41a1be6c4d19ef340e989473f58 | 1 |  |  | A typed `/world-switch 2` never reaches the place reading that D5 puts into the entry. For each entry with a world argument, `State::check` first calls `world_arg`, which refuses `2` with `no world is named 2`. A key goes around that check through `run_entry`, so the statement of D4 and I8 that a key and a typed command share one check is not true either. |
| R-8 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","D5: `world-switch` takes a place"],"exactly one character from `1` to `9`"] | fixed | 2f1a69860e9cc41a1be6c4d19ef340e989473f58 | 1 |  |  | No planned test gives `world-switch` the upper edge 9. The planned cases are 1, 2, 3, 0 and 12, so a range that ends at 8 passes them all. The test that checks each of the nine places today, `world_switch_rows_match_their_index`, goes away with the nine entries, and no task replaces it. |
| R-9 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/terminal-client/spec.md","Requirement: The leader, W and a digit switch to a world"],"the key sequences `leader w 1` to `leader w 9` SHALL make the world at that place in the top row the current world"] | fixed | 2f1a69860e9cc41a1be6c4d19ef340e989473f58 | 1 |  |  | No planned test holds each default sequence `leader w <n>` to the place `<n>`. The scenarios press only the digits 1, 2 and 3, and the help scenario reads only the first two. The test `the_default_keymaps_hold_the_keys_of_the_file` compares the keymap with the file itself, so a line `"leader w 9" = "world-switch 8"` passes every test. |
| R-10 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/client-config/spec.md","Requirement: The step key-arguments rewrites the old values"],"`world-switch-<n>` with `<n>` from 1 to 9"] | fixed | 2f1a69860e9cc41a1be6c4d19ef340e989473f58 | 1 |  | severity? blocker 0.78 | No planned test holds each row of the migration table to its own place, and none tests the edges 1 and 9. `key_argument_values_pass_the_check` checks only that a new text is valid and that there are eleven rows, and the migration scenarios use only the places 2 and 3. A row that turns `world-switch-9` into `world-switch 8` passes, and the migration then silently changes what a key of a player does. |
| R-11 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["tasks.md","2. The argument of a binding"],"from each run of a key, a wheel step and a key sequence"] | fixed | 2f1a69860e9cc41a1be6c4d19ef340e989473f58 | 1 |  |  | No planned test runs a wheel step with an argument. The wheel runs its entry in its own function, with two calls that pass `None`, apart from the path of a key and of a sequence. If the build leaves `None` there, `"wheel-down" = "world-switch 2"` loads and then only warns that the entry needs a world, and each planned test still passes. |
| R-12 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","Reuse"],"The check of an argument at a run: the function `arity` of `crates/mu-model/src/commands.rs`, with no change."] | fixed | 2f1a69860e9cc41a1be6c4d19ef340e989473f58 | 1 |  |  | The design reuses `arity` as the only shared check, but typed commands also pass `State::check`, which refuses the text `2` as an unknown world before `world-switch` reads a place. |
| R-13 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D9: The step `key-arguments`"],"It reads the bindings with the function `bindings_mut` of `crates/mu-server/src/migrate/command_names.rs`, which becomes `pub(super)`."] | fixed | 2f1a69860e9cc41a1be6c4d19ef340e989473f58 | 1 |  | severity? suggestion 0.70 | The new step shares only `bindings_mut`, so it must write again the find and the comment-keeping replace of `command-names`, with only the table changed. |
| R-14 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D10: The pages and the change note"],"The proposal lists the pages under \\"Pages and words\\"."] | fixed | 2f1a69860e9cc41a1be6c4d19ef340e989473f58 | 1 |  | severity? should-fix 0.82 | pap-6: D10 relies on the list of the proposal for the pages. For the command reference that list misses the sentence that an entry with the context `none` needs an argument, so no key can run it, and the 12 entries with that context. Both are false after the change.; pap-7: D10 relies on the list of the proposal for the pages, and that list names only the page for TinyFugue for the new power of a key. The pages for Atlantis and Potato also say that no key sends a text of your choice, so two pages stay false. |
| R-15 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D6: The names of the entries of a pane tab"],"`crates/mu-model/src/texts.rs`, `crates/mu-model/src/edge.rs`, `crates/mu-tui/src/registry.rs` and `ENTRY_NAMES`."] | fixed | 2f1a69860e9cc41a1be6c4d19ef340e989473f58 | 1 |  | severity? should-fix 0.65 | D6 and task 4.1 rename the entries in `crates/mu-model/src/edge.rs`, but that file holds neither `tab-next` nor `tab-send`. It holds only the variants TabNext and TabSend, and the design does not say whether they change. |
| R-16 | 1 | 1 | suggestion | in-change |  | ["artifact",["proposal.md","What Changes"],"It is the text of the command with no slash"] | fixed | 2f1a69860e9cc41a1be6c4d19ef340e989473f58 | 1 |  |  | The value of a binding is meant to be the text of the command with no slash, for any argument. Two parsers read it: the new split in `check_keys` and `command::parse`. Only three fixed examples tie the spaces of the two together. |
| R-17 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D1: The value of a binding"],"The entry `none` with an argument is refused with `none takes no argument`."] | fixed | 2f1a69860e9cc41a1be6c4d19ef340e989473f58 | 1 |  | severity? should-fix 0.82 | The order of D1 gives an odd result for `none` with only spaces after it, and for a value that is empty or starts with a space. `"none "` is not equal to `none`, has no argument for step 4, and falls to step 5 with `no entry is named none`, while the spec says that an empty argument counts as none. An empty entry name gives the reason `no entry is named ` with no name. |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/key-arguments/.openspec.yaml | 9abe25e580c259ee1078730fb7ee2fdfe5828630 |  |
| openspec/changes/key-arguments/clarify.md | 5256825599452fe66f2d0ba28643c94103cbca16 |  |
| openspec/changes/key-arguments/design.md | d58ac4742c9b8cc7142d17c5c161d426c6ccf4ce |  |
| openspec/changes/key-arguments/explore.md | 254e74019ad80acfa7cc65cba618b1b6ed928352 |  |
| openspec/changes/key-arguments/proposal.md | 60d4b65a9fcab0e12d22a0b6ce042a8ac5878c33 |  |
| openspec/changes/key-arguments/specs/client-commands/spec.md | fb7c7700d291f7ff13e77deaa3f993aa1a99fc79 |  |
| openspec/changes/key-arguments/specs/client-config/spec.md | cc9e7cbf6b25c7c47a7efe39f0dd915468108b4c |  |
| openspec/changes/key-arguments/specs/client-model/spec.md | dfec1c462a768ad2240d04740e9f0e947233bbbe |  |
| openspec/changes/key-arguments/specs/client-statusline/spec.md | 31f4789cc15a8a7eb61f5affa1027b27276c607e |  |
| openspec/changes/key-arguments/specs/command-completion/spec.md | 8b4433dce0f545f6f4433f92b56ee69f2c1980e4 |  |
| openspec/changes/key-arguments/specs/entry-view/spec.md | f6e09f32181edde234efd08f26e579c5c18ba3d2 |  |
| openspec/changes/key-arguments/specs/key-sequences/spec.md | e495c21ca571908d23a67da4edf8a8ab44db2bdb |  |
| openspec/changes/key-arguments/specs/layout-editing/spec.md | f11c34386b028f8b0d7be9747dee30ca48e1da54 |  |
| openspec/changes/key-arguments/specs/terminal-client/spec.md | 7eede62c89a8d328a10d94d9a0cf1b0414706edf |  |
| openspec/changes/key-arguments/tasks.md | sha256:716e7619b58c220bd7e0af87260a1283521e40b66ee479ad4630d376e55db334 |  |
