# Design

## Context

See `proposal.md` for the reason. `explore.md` holds the facts, the choices and the tests behind this design.

The planning base is the commit `a147db92` of `main`. It holds the archive of `change-divider-rows`, so each delta of this change starts from the specs of that commit. Task 1.1 compared the specs with `main` at the commit `0243f535`, and found no difference.

Three facts shape the approach:

- No spec quotes the exact words of a help text, a notice or an error. So the change of the words in the specs and the change of the texts in the code are two separate pieces of work.
- The specs change only through the deltas of a change. A large sweep of words through deltas has a precedent, the archived change `2026-12-20-command-names`.
- OpenSpec refuses a MODIFIED requirement that leaves out a scenario of the current spec, and it knows a scenario by its title. So a delta cannot give a scenario a new title. The source of the installed OpenSpec shows this check in `validator.js`.

## Goals / Non-Goals

**Goals:**

- One rule, with one home, that each later change of #883 and the surface of #751 can cite.
- No text that a person reads says "id" for a chosen name.
- A form of the id that fits a world, a device, a block and a surface, decided before the first of them is built.

**Non-Goals:**

- A new id for any thing. This change gives nothing an id.
- A change of an identifier, a machine key, a wire format or a file format.

## Decisions

### D1: The rule has three homes, one for each reader

- The glossary gets the entries "id" and "name", in the form of the other entries, with the lines "Not" and "Do not say". A player reads it.
- A new decision page, `decisions/ids-and-names.md`, holds the rule, its reasons, D6 and D7. A contributor reads it.
- A new capability, `ids-and-names`, holds the rule as a requirement on the texts of mu. A test reads the texts.

The entry "id" names only the things that have an id today: the journal, an event and one start of the server. The decision page says that a world, a device, a block and a surface each get an id, because a decision page states a decision before the code follows it. The page `decisions/surfaces.md` does the same.

Alternative: put the rule only in the glossary. The glossary has no room for the reasons and for the form of an id, and no test can read a docs page.

### D2: Four names follow the rule in this change

The name of a world, of a block, of a line rule and of a script. The name of a game and of a character are the two parts of the name of a world, so they follow with it. The owner confirmed the line rule and the script on 2026-12-26.

A stream, a layout, a world type and a device have a "name" in each text today, so they need no change.

### D3: The words of the specs change by one table of rules

Each MODIFIED block is the requirement of the planning base with these rules applied, and nothing else:

1. Outside of code text, "id" becomes "name", "ids" becomes "names", "an id" becomes "a name" and "Ids" becomes "Names".
2. A real id keeps its word: "journal id", "event id", "instance id", "content id", "image id" and "process id". Five requirements also keep an "id" that is an event id or a layout id: "A change of the layout needs the shown layout" (the id of the layout), "A restore reads a backup of the version 1", "The server moves an older journal file to the current format", "A move that loses another event fails" and "A rename keeps the history of the world" (the id of an event).
3. Code text between backticks stays as it is. The one exception is the placeholder `<id>`: it becomes `<world>`, `<block>`, `<script>` or `<name>` by the thing that it stands for, and `<name>` is for a line rule. Two things in one text keep two placeholders, such as `scripts/types/<name>/<script>.lua`. It stays `<id>` where it stands for the journal id.
4. The key `id` of a machine format stays, and so does a scenario about that key, such as "A field id in a rule".
5. Where rule 1 gives a sentence such as "names the name", the sentence names the thing in place of the word: "an error that names the world". The same holds for "the name of the table SHALL be its name", which becomes "the name of the table SHALL be the name of the rule".
6. Two requirements used "name" for the kind of a block. In `client-layout`, "The default id SHALL be the name of the block" becomes "The default name SHALL be the kind of the block, but `main` for an `output`." In `config-store`, an entry of `DescribeLayout` held "its id, its name", and it now holds "its name, its kind".
7. Two requirements were at the length limit of OpenSpec. Their new text keeps the meaning in fewer words: "Each block has a stable name" and "UseLayout can set the layout of one world".
8. A title of a requirement follows rules 1 and 5. Twelve requirements get a new title through RENAMED.
9. The title of a scenario stays, as D4 says.

No requirement changes what mu does. The file `word-changes.txt` of this change lists each changed piece of text, so a reader can check the 117 blocks without a read of each whole block.

Alternative: edit `openspec/specs/` directly, outside of a delta. No commit of the repository does that, and a direct edit would pass no validation and no review of the change.

### D4: The title of a scenario stays

56 scenario titles in 13 capabilities say "id" for a name, such as "An id twice". They stay in this change:

- `world-config`: 14
- `client-layout`: 10
- `world-rename`: 7
- `event-journal`: 5
- `world-sessions`: 4
- `config-store`: 3
- `layout-editing`: 3
- `world-editing`: 3
- `line-rules`: 2
- `world-import`: 2
- `client-commands`: 1
- `journal-backup`: 1
- `player-names`: 1

Three requirements have such a title and no other "id", so they get no delta: "EditLayout changes one line of a layout" of `config-store`, and "A rename gives the layout entries the new key" and "An attached client follows a rename" of `world-rename`.

A test has the name of its scenario. A test name is an identifier, so the tests of these scenarios keep their names until #904.

Alternative: REMOVED and ADDED in place of MODIFIED. OpenSpec refuses a change that removes a requirement and adds it again under the same title. So each of the 37 requirements with such a title would need a new title too, and would be a removal that the proposal must mark as breaking. None of them breaks anything.

Alternative: a direct edit of the titles in `openspec/specs/`. The owner refused it, because a spec changes only through a change.

### D5: Each text of mu that says "id" for a name gets new words

| File | Text today | New text |
|---|---|---|
| `crates/mu-cli/src/world.rs` | Print the id of each configured world | Print the name of each configured world |
| `crates/mu-cli/src/world.rs` | The id of the world, `<game>/<character>` (7 places) | The name of the world, `<game>/<character>` |
| `crates/mu-cli/src/world.rs` | Ask the server to give a disconnected world a new id. | Ask the server to give a disconnected world a new name. |
| `crates/mu-cli/src/world.rs` | The new id of the world, `<game>/<character>` | The new name of the world, `<game>/<character>` |
| `crates/mu-cli/src/world.rs` | {id}: no configured world has this id | {id}: no configured world has this name |
| `crates/mu-cli/src/world.rs` | usage line `<ID>` of `show`, `match`, `input`, `password-set`, `remove` and `add` | usage line `<WORLD>`, by a `value_name` on the argument |
| `crates/mu-cli/src/layout_verb.rs` | usage line `<ID>` of `block-hide`, `block-rename`, `block-size` and `output-set` | usage line `<BLOCK>`, by a `value_name` on the argument |
| `crates/mu-cli/src/world_import.rs` | Import only the worlds whose id, such as … | Import only the worlds whose name, such as … |
| `crates/mu-cli/src/world_import.rs` | Import no world whose id matches this regex … | Import no world whose name matches this regex … |
| `crates/mu-cli/src/layout_verb.rs` | The id of the block (3 places) | The name of the block |
| `crates/mu-cli/src/layout_verb.rs` | The new id of the block | The new name of the block |
| `crates/mu-cli/src/layout_verb.rs` | The number of the line, or the id of its block (2 places) | The number of the line, or the name of its block |
| `crates/mu-cli/src/layout_verb.rs` | The id of the output | The name of the output |
| `crates/mu-cli/src/layout_verb.rs` | A world id, for the layout of that world | The name of a world, for the layout of that world |
| `crates/mu-cli/src/layout_verb.rs` | A world id. A change of a built-in layout then … | The name of a world. A change of a built-in layout then … |
| `crates/mu-cli/src/restart.rs` | {line:?} is not <id>=up or <id>=down | {line:?} is not <world>=up or <world>=down |
| `crates/mu-cli/src/server.rs` | value name `ID=env:NAME` | value name `WORLD=env:NAME` |
| `crates/mu-cli/src/server.rs` | {value:?} has no `=`: write <id>=env:<NAME> | {value:?} has no `=`: write <world>=env:<NAME> |
| `crates/mu-cli/schemas/journal-backup-v1.schema.json` | The world id: the game and the character. | The name of the world: the game and the character. |
| `crates/mu-cli/schemas/journal-backup-v2.schema.json` | The world id at the start of the backup: the game and the character. | The name of the world at the start of the backup: the game and the character. |
| `crates/mu-config/src/world_id.rs` | {:?} is not a world id of the form <game>/<character>: … | {:?} is not a world name of the form <game>/<character>: … |
| `crates/mu-config/src/world_id.rs` | {:?} is not a world id of the form <game>/<character>, and not the name of a game: … | {:?} is not a world name of the form <game>/<character>, and not the name of a game: … |
| `crates/mu-config/src/world_id.rs` | a world pattern with no * and no ? is a world id of the form <game>/<character> | a world pattern with no * and no ? is a world name of the form <game>/<character> |
| `crates/mu-config/src/layout/step.rs` | an id starts with a letter from a to z | a name starts with a letter from a to z |
| `crates/mu-config/src/layout/step.rs` | an id holds only … | a name holds only … |
| `crates/mu-config/src/layout/step.rs` | an id has at most 64 characters | a name has at most 64 characters |
| `crates/mu-config/src/layout/step.rs` | an id is not a word of the sentences | a name is not a word of the sentences |
| `crates/mu-config/src/layout/change.rs` | no block of the layout has this id | no block of the layout has this name |
| `crates/mu-config/src/layout/change.rs` | another block of the layout has this id | another block of the layout has this name |
| `crates/mu-config/src/layout/mod.rs` | no output of the layout has this id | no output of the layout has this name |
| `crates/mu-config/src/layout/table.rs` | outputs: two tables have this id | outputs: two tables have this name |
| `crates/mu-config/src/layout/tree.rs` | an earlier line places a block with this id, so give this block its own id with `as` | an earlier line places a block with this name, so give this block its own name with `as` |
| `crates/mu-config/src/stream.rs` | a pattern holds only *, ? and the characters of an id (… | a pattern holds only *, ? and the characters of a name (… |
| `crates/mu-core/src/rules.rs` | is a rule inside a rule. Put an id with a dot in quotes | is a rule inside a rule. Put a name with a dot in quotes |
| `crates/mu-core/src/rules.rs` | an earlier rule has this id | an earlier rule has this name |
| `crates/mu-core/src/world/resolve.rs` | no built-in type has an entry of this kind with the id {id} | no built-in type has an entry of this kind with the name {id} |
| `crates/mu-core/src/world/dir.rs` | not a script of a layer: scripts/global/<id>.lua, scripts/types/<name>/<id>.lua, scripts/games/<game>/<id>.lua or scripts/characters/<game>/<character>/<id>.lua | the same text with `<script>` in place of each `<id>` |
| `crates/mu-core/src/world/check.rs` | the id {} repeats in this layer | the name {} repeats in this layer |
| `crates/mu-core/src/journal/file.rs` | the id {name:?}: {error} | the name {name:?}: {error} |
| `crates/mu-model/src/key.rs` | block id | block name |
| `crates/mu-model/src/commands.rs` | set the size of a block: its id, then 30%, 12, max 3 or fill | set the size of a block: its name, then 30%, 12, max 3 or fill |
| `crates/mu-model/src/commands.rs` | rename a block: its id, then the new name | rename a block: its name, then the new name |
| `crates/mu-model/src/commands.rs` | an output: its id, then show, omit, worlds or group, then its value | an output: its name, then show, omit, worlds or group, then its value |
| `crates/mu-model/src/commands.rs` | remove a line of the plan, by its number or the id of its block | remove a line of the plan, by its number or the name of its block |
| `crates/mu-model/src/commands.rs` | replace a line of the plan: its number or id, then a sentence | replace a line of the plan: its number or the name of its block, then a sentence |
| `crates/mu-model/src/layouts.rs` | /block-size needs the id of a block and a size | /block-size needs the name of a block and a size |
| `crates/mu-model/src/layouts.rs` | /block-rename needs the id of a block and a new name | /block-rename needs the name of a block and a new name |
| `crates/mu-model/src/layouts.rs` | {id}: no output of the layout has this id | {id}: no output of the layout has this name |
| `crates/mu-model/src/layouts.rs` | {world} is no world id, so the layout of no world changes | {world} is no world name, so the layout of no world changes |
| `crates/mu-server/src/host.rs` | {0}: the id is both a fake world and a configured world | {0}: the name is both a fake world and a configured world |
| `crates/mu-server/src/host.rs` | {0}: the fake world was not given to the builder as a fake id | {0}: the fake world was not given to the builder as the name of a fake world |
| `crates/mu-server/src/host.rs` | {0}: the host already has a fake world with this id | {0}: the host already has a fake world with this name |
| `crates/mu-server/src/store.rs` | a fake world has the id {id}, so the server ignores this world | a fake world has the name {id}, so the server ignores this world |
| `crates/mu-server/src/store/rename.rs` | gives the journal the new id | gives the journal the new name |
| `crates/mu-server/src/store/rename.rs` | {old}: a fake world has this id, so the server does not rename it | {old}: a fake world has this name, so the server does not rename it |
| `crates/mu-server/src/store/rename.rs` | {old}: no configured world has this id | {old}: no configured world has this name |
| `crates/mu-server/src/store/rename.rs` | {new}: the world has this id already | {new}: the world has this name already |
| `crates/mu-server/src/store/rename.rs` | {new}: the journal holds the history of an earlier world with this id, so no world can take the id | {new}: the journal holds the history of an earlier world with this name, so no world can take the name |
| `crates/mu-server/src/store/worlds.rs` | {id}: a fake world has this id, so the server does not write it | {id}: a fake world has this name, so the server does not write it |
| `crates/mu-server/src/store/worlds.rs` | {id}: no configured world has this id: {deleted} does not exist | {id}: no configured world has this name: {deleted} does not exist |

The texts of `crates/mu-cli/src/world.rs`, `world_import.rs` and `layout_verb.rs` are the help of the verbs. `clap` reads them from the doc comments of the arguments, and it makes the word of a usage line from the name of the field. The fields keep their names, so a `value_name` gives the new word. No other comment changes in this change.

Some snapshots of `crates/mu-tui` hold a text of `crates/mu-model`. The task of the terminal client accepts only a snapshot whose one change is such a text.

Enforcement: the scenarios of `ids-and-names` hold eight texts with their exact words. One test reads the help text and the argument word of each entry of the command registry, and one test reads the help of each verb under `mu world` and `mu layout`. A review reads the other texts against this table. The last task also searches each string and each help comment of the code for the whole word.

### D6: A machine key and an identifier keep `id` until #904

A person does not read these as prose, and each of them needs a plan for the code that reads it:

- the types `WorldId` and `BlockId`, each variable and each function with `id` in its name, and the names of the tests
- the comments of the code
- the fields of the API in `crates/mu-proto/proto/mu/v1/portal.proto`. The message `DescribedBlock` there has the field `id` for the name of a block and the field `name` for its kind, so #904 renames both
- the keys of each `--json` output
- the key `id` of a script in the TOML that `mu world show` prints
- the key `id` of the Lua table `mu.world`
- the field names of logs and of spans

So a guide that shows such a key keeps `id` in the code text, and says "name" in the prose beside it.

### D7: The form of an id, for the later changes

This change builds no id. The decision page states the form, so that #905, #906, #907 and #751 build the same thing:

- An id is a ULID. The workspace has the crate `ulid`, and each id that mu stores today is a ULID.
- mu writes an id as 26 characters in upper case. The name of a world, of a block and of a device holds no upper-case letter, so for these three a text is never both a name and an id. A line rule and a script get no id.
- The short form for a person is the last 8 characters, which are a part of the random half.
- A person sees an id only on request. mu shows a name in each place. An id is in machine output and in the backup file, and no command takes an id. A thing with no name, such as a surface, shows the short form of its id.
- The id of a world is the key that the journal holds for the world today.

The form fits a surface. A device can make a ULID with no call to the server, so the device gives the id of its surface. The text of a ULID holds no `#` and no `/`. So stored data can hold two fields, the id of the device and the id of the surface, and a person sees `device#surface`, with the name of the device and the short form of the surface. `explore.md` holds the test of this, A2. The decision page links to the part "The identity of a surface" of `decisions/surfaces.md` for these facts, and does not state them again.

Alternative: a UUID. The workspace uses `uuid` only for two ids that it never stores. A ULID sorts by its time, and the journal already depends on that.

### D8: No stored data moves, and the hash chain stays

This change edits no table, no file format and no field of the API. So it ships no migration, and the page `contributing/stored-data` asks for none.

The design still states what a change of the key of a world would do, because the later changes depend on it:

- The journal holds one SHA3-512 chain over the whole file. The hash of an event covers the 16 bytes of the key of its world, and not the name.
- A rename of a world changes one row of the table `worlds`. It changes no event and no hash.
- A new key for a world, or a key of another form, would change the input of each hash of that world. The whole file then needs a new chain. A migration of the journal writes a new file, checks both chains and compares the events. Its time is linear in the events, about 11 seconds for 1 million lines, and it needs free space for three files.
- #905 keeps the key that the journal has, so it writes no new chain.

### D9: The order with other work

- This change starts from a `main` that holds the archive of `change-divider-rows`. No file under `openspec/specs/` changes before the archive of this change.
- #888 changes the words for a row in some of the same requirements. A MODIFIED block replaces the whole requirement, so the change that lands second must copy the requirement from the new `main` and apply its own words again. The first task of this change does that check. The last task repeats it before the merge, and the author repeats it once more before the archive, because `openspec validate` does not compare the text of a MODIFIED block with `main`.
- #904 does not start before this change is merged and archived.

## Risks / Trade-offs

- [The deltas are stale after another change edits one of the 26 capabilities] → The first task compares the specs of `main` with the planning base, and writes each stale block again by the rules of D3.
- [A review of 117 blocks costs much, and each block changes no behaviour] → `word-changes.txt` lists each changed piece of text. D3 states that nothing else changes, and a review can check that claim against the file.
- [A text of mu that the table of D5 missed] → The last task searches the code with a fixed pattern, and the test of the registry reads each help text.
- [The specs say "name" while 56 scenario titles and each identifier still say "id"] → D4 and D6 name what stays and which change ends it.
- [A script or a tool of a user reads an error text] → The change note names the new words. No machine output changes.

## Migration Plan

None. The change ships as one pull request. A revert of the pull request restores each text.

## Open Questions

None. The owner decided on 2026-12-26 that a scenario gets a new title only through an OpenSpec change. OpenSpec has no way to do that, so the 56 titles of D4 stay. The project of OpenSpec holds this gap as its issue 1697 (Fission-AI/OpenSpec), and its pull request 1843 proposes a way for a MODIFIED block to declare a renamed scenario. No new report is needed. When a release of OpenSpec holds that way, a later change gives the 56 titles their new word.

## Requirement map

| Requirement | Decision |
|---|---|
| mu says name for a name that a person chose | D1, D5 |
| One registry names each entry | D3 |
| The blocks of the screen | D3 |
| An output shows the lines of its name | D3 |
| At most one output is the main output | D3 |
| A layout can hold several editors | D3 |
| Each block has a stable name | D3 |
| A bad sentence makes its layout bad | D3 |
| A plan that mu writes again gives the same screen | D3 |
| The client draws dividers and title rows | D3 |
| The tab label | D3 |
| The fields of a tab label | D3 |
| The client draws the layout of the current world | D3 |
| An output can show the streams of a set of worlds | D3 |
| A line in an output of a set of worlds names its owner | D3 |
| A world sends a line by its own layout | D3 |
| Block names and stream names are lower case | D3 |
| A place changes no table | D3 |
| An output shows the streams of its table | D3 |
| The guide of the layouts describes the tables | D3 |
| The tables of a layout are checked | D3 |
| A bad list of worlds is refused | D3 |
| A pane with a group shows its tabs in the title row | D3 |
| A tab of an output with worlds belongs to one world | D3 |
| A renamed block joins a shared pane | D3 |
| A snapshot names the pane of a world | D3 |
| A change of the layout needs the shown layout | D3 |
| The completion menu sits on the editor | D3 |
| The statusline shows two lists of segments | D3 |
| The segments of the statusline | D3 |
| Completion offers names and then values | D3 |
| The layout files | D3 |
| SaveLayout with a key sets the entry of a world | D3 |
| The world layouts table names a layout for a world | D3 |
| A bad world layouts entry | D3 |
| EditLayout of a built-in layout can name a world | D3 |
| UseLayout can set the layout of one world | D3 |
| A reload prints each change of a world | D3 |
| The server passes the renames of a save | D3 |
| mu layout block-rename renames a block | D3 |
| DescribeLayout gives the panes of a layout | D3 |
| A renamed world keeps its positions | D3 |
| The argument step asks for the argument | D3 |
| One sequence for all worlds | D3 |
| Each event of the file is chained by a hash | D3 |
| Each world of the file has a world key | D3 |
| The journal gives the history of a world a new name | D3 |
| An event line holds each field of the event | D3 |
| A restore refuses a backup that does not check | D3 |
| A restore reads a backup of the version 1 | D3 |
| The server moves an older journal file to the current format | D3 |
| A move that loses another event fails | D3 |
| The block commands hide and resize a block | D3 |
| The plan commands show and edit the lines | D3 |
| A key or a click picks the block of a stack | D3 |
| The output-set command changes the table of an output | D3 |
| The output-set command takes a list of worlds | D3 |
| The output-set command sets the group | D3 |
| The last row of arrange mode names the state and its keys | D3 |
| The block-rename command renames a block | D3 |
| A bad or taken name renames nothing | D3 |
| Arrange mode sets what a pane shows | D3 |
| A rule is a match part and actions | D3 |
| The fields of a rule are checked at the load | D3 |
| A stream name follows the rule of a block name | D3 |
| A name with a dot needs quotes | D3 |
| The rules run from the character to the built-in type | D3 |
| A rule with stop ends the check | D3 |
| A search reads one world or each world | D3 |
| The scripts run from the character to the built-in type | D3 |
| A call has a step limit | D3 |
| A script writes to the log through mu.log | D3 |
| Each built-in type holds its command scripts | D3 |
| A layer turns a command script off or replaces it | D3 |
| A reconnect names its world in a pane of many worlds | D3 |
| The own character gives no name | D3 |
| The top row of the frame names the world, the kinds and the time | D3 |
| The review step names what goes to the game | D3 |
| The top row is the tabs block | D3 |
| The tab of a world marks unseen news | D3 |
| The choice of a pane for the scroll keys ends | D3 |
| Each character file makes one world | D3 |
| Rules and scripts accumulate | D3 |
| Show names the source of each value | D3 |
| The server holds the configured worlds | D3 |
| A script is a file in the directory of its layer | D3 |
| A Lua file with no layer is an error | D3 |
| Show lists the scripts of a world in their run order | D3 |
| A built-in type holds scripts | D3 |
| Rules and scripts have separate names | D3 |
| Disable names rules and scripts apart | D3 |
| The global layer disables what a built-in type holds | D3 |
| Show lists the rules of a world in the order of the check | D3 |
| The line rules of the built-in types | D3 |
| mu world add writes a new world | D3 |
| mu world remove deletes the character file | D3 |
| An add checks the world before it writes | D3 |
| An add refuses a world that exists | D3 |
| A remove refuses a world that it cannot remove | D3 |
| An add or a remove of a world that the engine still has | D3 |
| A remove of a world that waits for its disconnect | D3 |
| mu world password-set stores a new password | D3 |
| The server knows the items that it made | D3 |
| The import makes one world for each character | D3 |
| The import changes no world that exists | D3 |
| A filter chooses the worlds by their name | D3 |
| A match that fails takes no world | D3 |
| mu world rename gives a world a new name | D3 |
| A rename keeps the history of the world | D3 |
| A rename refuses a world that it cannot move | D3 |
| A rename refuses a name that it cannot take | D3 |
| A rename refuses a name that the journal knows | D3 |
| A rename that the server cannot finish exits with status 1 | D3 |
| The rename verb follows the rules of the world verbs | D3 |
| The name of a world names one character on one game | D3 |
| The fake world stands in for a game | D3 |
| ListWorlds gives the state of each world | D3 |
| A reload leaves a fake world alone | D3 |

## Reuse

- The decision page `docs/src/content/docs/decisions/ids-and-names.md` (new) follows the form of `docs/src/content/docs/decisions/surfaces.md`.
- The glossary entries follow the form of the entries of `docs/src/content/docs/glossary.md`.
- The test of the help texts follows the tests of the registry in `crates/mu-tui/tests/keymap.rs`. It reads the table `ENTRIES` of `crates/mu-tui/src/registry.rs`, which holds the shared entries of `crates/mu-model/src/commands.rs` too.
- The test of the notice follows the tests of `crates/mu-model/tests/commands.rs`.
- Four scenarios need no new test. The test `the_history_of_a_removed_world_is_refused` of `crates/mu-cli/tests/world_rename.rs` holds the case of "A rename to a name that the journal knows". The test `a_bad_id_is_a_usage_error` of `crates/mu-cli/tests/world_rename.rs` runs the command of "A text that is no name of a world". The test `an_id_twice` of `crates/mu-cli/tests/layout.rs` holds the lines of "A block name that an earlier line has". The test `a_global_disable_of_the_other_kind` of `crates/mu-cli/tests/world_config.rs` holds the file of "A disabled rule that no built-in type holds". Each of them gets the new text in its list of texts.
- The test of a block name that starts with a digit uses the helper `bad_layout` of `crates/mu-cli/tests/layout.rs`.
- The test of the help of the verbs uses the helper `listed_verbs` of `crates/mu-cli/tests/cli.rs`.
- The form of an id comes from the crate `ulid`, which `crates/mu-core/src/journal/file.rs` uses for each id of the journal. This change adds no dependency.

## Invariants

- I1: No entry of the command registry holds the word `id` in its help text or in the word of its argument. Enforced: `crates/mu-tui/src/registry.rs`. Test: `the_help_texts_of_the_registry` in `crates/mu-tui/tests/keymap.rs`.
- I3: The help of no verb under `mu world` holds the word `id`, in any case of its letters. Enforced: `crates/mu-cli/src/world.rs`. Test: `the_help_of_the_world_and_layout_verbs` in `crates/mu-cli/tests/cli.rs`.
- I4: The help of no verb under `mu layout` holds the word `id`, in any case of its letters. Enforced: `crates/mu-cli/src/layout_verb.rs`. Test: `the_help_of_the_world_and_layout_verbs` in `crates/mu-cli/tests/cli.rs`.
- I5: The help of no verb under `mu world import` holds the word `id`, in any case of its letters. Enforced: `crates/mu-cli/src/world_import.rs`. Test: `the_help_of_the_world_and_layout_verbs` in `crates/mu-cli/tests/cli.rs`.
- I2: The change edits no wire format and no format of stored data. Enforced: `crates/mu-proto/proto/mu/v1/portal.proto`. Test: none: the change edits no such file, and the review reads the list of the changed files.

## Not covered

- A text of mu that says "id" for a name and that the table of D5 does not list. The search of the last task finds most of them. A text that the search misses stays until a reader reports it.
- The texts of a log and of a span. A field name there is a machine key, as D6 says.
- The words of a script that a user wrote, and of a configuration file of a user. mu does not edit them.
- The titles of 56 scenarios, as D4 says.
- A text of another program that mu shows, such as an error of the operating system or of a library.
