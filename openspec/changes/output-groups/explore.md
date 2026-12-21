---
name: output-groups
mode: short
status: adopted
recall: done
---
# Exploration: output-groups

## Problem

Question: How does one output pane show one tab for each stream or for each person, with no edit of the layout, and how does the player reply to a person from that tab?

Why: Today a player who wants one tab for each channel writes one output line and one table for each channel, and edits the layout for each new channel. Pages have no such form, because a layout cannot name a person. A reply to a page needs the full command of the game.

If nothing is done: Each new channel needs an edit of the layout, the pages of all persons stay in one log, and the two sides of a talk are not in one place, because the echo of a sent page names nobody.

- K1: A tab comes from the data. No edit of the layout makes or removes a tab (owner, task of 2026-12-20).
- K2: The rules of the tabs and of the reply are in mu-model, and the terminal client only draws them (owner, record k8z6psssy9).
- K3: Each command name follows the decision page Command names, and the dictionary in code has a test.
- K4: A change to the format of stored data ships a migration (rule emdksk4pxe), in the form of doctor for a configuration file.
- K5: No sent line is treated as a possible password (record zvtgrwe9b3).

## Assumptions

| id | assumption | if false | status | evidence | memory |
|---|---|---|---|---|---|
| A1 | A new optional field of a layout table or of the table `names` needs no migration step, because each old file still loads | Each old file needs a step of `STEPS` | tested | `docs/src/content/docs/contributing/stored-data.md` says that a step moves an old form that no longer loads. `TableFile` and `NamesFields` read a missing field as absent (`crates/mu-config/src/layout/table.rs:28`, `crates/mu-core/src/world/layer.rs:255`) | none: the stored-data page is the home of this rule |
| A2 | The lines of a pane keep no streams and no names, so the core must choose the tab of a line when the line arrives | The client can choose the tab when it draws | tested | `Record` in `crates/mu-model/src/state/lines.rs:47` holds no streams. `crates/mu-model/src/server.rs:205` drops them after `route` | none: a fact of the code |
| A3 | The echo of a sent page names nobody today, so the server needs new patterns for the other persons of a page | The existing `names.patterns` are enough | tested | `crates/mu-core/src/world/types/tinymux.toml:12` has patterns only for a received page. `player-names` spec "Lines of TinyMUX" gives no name for `You paged Bob with ‘hi’` | none: a fact of the code |
| A4 | A list of names joined by `, ` is read back as the same names by the list parser of mu, and the built-in servers accept it after their page command | A reply to several persons fails on a game | accepted | `player-names` spec "Three forms of a list" (`P Jo Ann, Bob=hi`). The game side is not tested, and a task reads the documentation of each server | none: the proposal lists it as not tested |
| A5 | The front of a stack is kept in the core, not in the client, so the shown tab can live in the core too | The shown tab is state of the client | tested | `LayoutSet.fronts` in `crates/mu-model/src/state/layout_set.rs:45` | none: a fact of the code |

## Choices

| id | question | answer | decided | hard | notice | shown |
|---|---|---|---|---|---|---|
| C1 | Where does a tab come from? | From the lines: one tab for each stream or each set of other persons. No edit of the layout | operator | no | yes | yes |
| C2 | Where do the rules live? | In mu-model. Only the terminal client draws them in this change | operator | no | no | yes |
| C3 | What is in a tab of an output with `worlds`? | One world: a tab for each world and stream, or each world and set of persons. The title row writes the character part first, such as `aria:Bob` | operator | yes | yes | yes |
| C4 | Which names? | The noun `tab` in the group Blocks, the entries `tab-next` and `tab-send <text>`, and the glossary term "tab" for each clickable name of a row. `pane-next` stays for stacks | operator | yes | yes | yes |
| C5 | Which keys of the table `names`? | `names.reply` for the page form with `{names}` and `{text}`, and `names.pages` for the patterns of the other persons of a page | operator | yes | yes | yes |
| C6 | Does a whisper share the tab of its person? | No: a whisper keeps its place in the log | operator | no | yes | yes |
| C7 | Do `tab-send` and `tab-next` carry the shown tab? | Yes: `Seen` holds the shown tab of each group pane. A mismatch stops `tab-next` with no notice and `tab-send` with a warning | operator | no | yes | yes |
| C8 | Which pane do the entries act on? | `tab-next` the first group pane in plan order. `tab-send` the one pane with `group = "player"`, refused with two | operator | no | yes | yes |
| C9 | How does an event name the other persons of a page? | A new field `page_names`, from `names.pages`. `player_names` stays as it is | agent | yes | no | yes |
| C10 | How does the page form reach the core? | A new field `reply_form` of a world in `ListWorlds`. The core writes the reply | agent | yes | no | yes |
| C11 | Does a tab step act after a change of the layout? | No: it stops with no notice, as `pane-next` | agent | no | yes | yes |
| C12 | How many tabs, and how long? | At most 32 beside `all`. A tab stays until the client stops or the layout on the screen changes. The replay of the journal makes them again | operator | no | yes | yes |
| C13 | Does the change need a migration step? | No, by A1 | agent | yes | no | yes |
| C14 | Is the API change BREAKING? | No: each field is new, and each side ignores a field that it does not know | agent | yes | no | yes |
| C15 | Can a command set `group`? | Yes: `/output-set <id> group stream, player or none` and `mu layout output-set --group` | agent | no | yes | yes |
| C16 | One pull request or two? | One | operator | no | no | yes |
| C17 | No reply on a channel and no count of new lines | Not in this change | operator | no | yes | yes |

## Triggers

| trigger | answer | reason |
|---|---|---|
| stores | yes | the layout field `group`, the keys `names.reply` and `names.pages`, and new API fields |
| adds | no | each part copies a pattern of the repository: the table field follows `worlds`, the patterns follow `names.patterns`, the tabs follow the stack and its title row, and no dependency is new |
| hard | yes | the stored names and the API fields |
| visible | yes | the tabs, the title row and two new entries |
| breaks | no | each field is new and optional. `pane-next` keeps its meaning. An older build reading a newer layout file is a downgrade, which the project does not support |

## Stored names

| id | name | renamed | moved | copied | merged | made again |
|---|---|---|---|---|---|---|
| N1 | the layout field `group` | not supported: a rename needs a step of `STEPS`, as `output-worlds` did | the table moves with the output id, and `group` with it | a copy of a layout keeps `group` | not supported: one table for each output id | a new table starts with no `group` |
| N2 | the keys `names.reply` and `names.pages` | not supported: a rename needs a step | a later layer replaces each key, as for `names.commands` | a copy of a layer keeps the keys | the later layer wins, as for the other keys of `names` | a new layer takes the keys of its type |
| N3 | the API fields `Event.page_names`, `World.reply_form`, `OutputTable.group`, `OutputChange.group` | not supported: a field number is never used again | not applicable | not applicable | not applicable | a removed field gets a reserved number, as `all_worlds` did |
| N4 | a tab | not stored: a tab is made from the lines of a pane | not stored | not stored | not stored | the replay of the journal makes it again |

## Options

| choice | option | depends on | source |
|---|---|---|---|
| C3 | a tab for each world and stream or person | none | output-worlds proposal, part "Not in this change" |
| C3 | a stream tab holds a stream of every world, and a person tab one world | none | clarify round 1 |
| C3 | a table with both `worlds` and `group` makes the layout bad | none | clarify round 1 |
| C4 | `tab-next` and `tab-send` | none | `crates/mu-tui/src/dictionary.rs` |
| C4 | `thread-next` and `thread-send` | none | clarify round 1 |
| C4 | `pane-next` and `output-send` | none | the draft proposal |
| C5 | `names.reply` and `names.pages` | none | clarify round 1 |
| C5 | `names.page_form` and `names.page_patterns` | none | clarify round 1 |
| C9 | a new field `page_names` | A3 | `crates/mu-proto/proto/mu/v1/portal.proto:158` |
| C9 | the other persons also go into `player_names` | A3 | the same file. Completion then ranks the receivers too |
| C10 | a new field `reply_form` of a world | none | `World.name_commands` in `portal.proto` |
| C10 | the server writes the reply on a new call | none | `crates/mu-server/src/service.rs` |
| C13 | no step, because each field is optional | A1 | `docs/src/content/docs/contributing/stored-data.md` |
| C13 | a step that writes the fields into each old file | none | `crates/mu-server/src/migrate.rs` |
| C14 | not BREAKING: new fields only | none | output-worlds clarify Q3 |
| C14 | a version check between client and server | none | output-worlds design, non-goals |

## Walkthrough

1. The player adds to a layout file:

   ```toml
   [outputs.pages]
   show = ["pages"]
   group = "player"
   ```

   and places `output as pages right of main, 30%`.
2. The game sends `Bob pages: hi`. The title row of the pane `pages` shows `[all] Bob`.
3. The player sends `page Jo Ann, Bob=hello`. The game echoes `You paged (Jo Ann, Bob) with 'hello'`. The title row shows `[all] Bob Bob+Jo Ann`.
4. The player clicks `Bob`. The title row shows `all [Bob] Bob+Jo Ann`, and the pane shows the two lines of the talk with Bob.
5. The player types `/tab-send see you` and presses Enter. mu sends `page Bob=see you` to the world, and the echo of the game shows in the tab of Bob.
6. The player presses the key of `tab-next`. The tab `Bob+Jo Ann` shows.
7. With the tab `all` in front, `/tab-send hi` is refused with a reason, and the text stays in the editor.

## Attack

| check | looked at | found |
|---|---|---|
| premise | A1 to A5, C9, C10, C13. `crates/mu-model/src/state/lines.rs`, `crates/mu-config/src/layout/table.rs` | none |
| old-data | N1, N2, A1. A layout file and a world file of 0.1.0 load with no new field | none |
| evidence | each tested row against its file. The operator's answers in clarify rounds 1 to 3 | none |
| cells | C11, C15 and C16 have hard no: each is code and a doc line, with no stored data | none |
| undecided | the walkthrough steps 3 and 5: the list form of a reply and the echo patterns, which the design decides by type | none |
| unasked | C15, the command that sets `group`, which the draft did not name. The operator accepted it | none |
| prior-art | the trigger adds is no, so no source is claimed | none |
| contradiction | C4 against the draft, which had `pane-next` step the tabs: the operator chose C4, and the proposal changes | none |

## Objections

None.

## Not yet specified

- The `names.pages` patterns and the `names.reply` form of each built-in type. The design writes them after a task reads the documentation of each server.
