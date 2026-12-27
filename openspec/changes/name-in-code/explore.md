---
name: name-in-code
mode: short
status: adopted
recall: done
---
# Exploration: name-in-code

## Problem

Question: Which identifiers of the code and which machine keys of mu say `id` for a chosen name, and what does each one become, so that `id` is free for the id of a world, of a device and of a block?

Why: Since the change `id-and-name`, the pages, the specs and the help say "name" for a chosen name. The code and the keys that a program reads still say `id` for that name. The next three changes give a world, a device and a block an id from the system. Each of them needs the word `id` in the types, in the API and in the output, and today a name holds that place. Issue #904 tracks the work.

If nothing is done: The change of the id of a world (#905) must either give a field `id` a new meaning with no new name, so that an old client reads an id as a name, or invent a third word. The code keeps two meanings of `id`, against the rule of the glossary.

- K1: An id is a value that the system gives and that never changes. A name is what a person chooses and can change. (the decision "Ids and names")
- K2: The owner decided on 2026-12-26 that all of them change: the types become `WorldName` and `BlockName`, the API fields become `name` with the same numbers, `WorldInfo.id` becomes `name`, the JSON and the TOML keys become `name`, and Lua gets `mu.world.name` while `mu.world.id` keeps the name for now. (issue #904, choice C4 of the exploration `id-and-name`)
- K3: No stored data changes. A change to the format of stored data needs a migration, and this change ships none.
- K4: An API field keeps its number and its type, so the bytes on the wire stay the same.
- K5: The terminal client and the later Mac app use one interface of the client model, so a change of a field there is a change for both.
- K6: Two changes in progress do not edit the same files. Issue #888 edits the same files and has no agent. If it starts, this work stops and the owner decides.
- K7: Before 1.0, the API and other behavior can change in a minor release. (engram 74pxf7tmx7)
- K8: A scenario gets a new title only through an OpenSpec change, and OpenSpec cannot rename a scenario in a delta today. The 56 scenario titles that say "id" stay.

## Assumptions

<!-- A1, A2. The status is open, tested, accepted or broken. The memory is the id of the engram record, or none: <reason> -->

| id | assumption | if false | status | evidence | memory |
|---|---|---|---|---|---|
| A1 | An API field that keeps its number and its type can get a new name with no change of the bytes on the wire, and no part of mu reads a field by its name. | A client of another build reads wrong fields, and the API fields keep their names. | tested | crates/mu-proto/build.rs:8 sets `.generate_json(false)`, so no JSON mapping of the API types exists. The API is binary protobuf. The repository holds no descriptor file, no reflection and no breaking-change check. | none: the code holds it |
| A2 | No file on disk and no SQL column holds a key `id` for a chosen name, and mu never reads back the TOML that `mu world show` prints. | The change needs a migration, which K3 forbids. | tested | A script name is a file name, and a rule name is a table key. A layer file with `[[scripts]]` is an error, crates/mu-cli/tests/world_config.rs:1909. A field `id` inside a rule is refused, crates/mu-cli/tests/world_config.rs:1738. In the journal, the device file and the presence file, the name of a world is in `worlds.name`, `positions.world` and `records.current_world`. | none: the code holds it |
| A3 | The compiler finds each use of a type, a field and a function that the change renames. | A use that is left breaks the build, so it cannot stay hidden. | tested | Rust refuses an unknown type, field and function. The folder `spikes/` is outside the workspace, so `spikes/native-log/src/bin/nlog.rs:15` needs its own build. | none: the language holds it |

## Choices

<!-- C1, C2. A thing that the change leaves out is a choice too. decided is operator or agent. hard (hard to undo), notice (the operator notices it in use) and shown (the operator saw it) are yes or no -->

| id | question | answer | decided | hard | notice | shown |
|---|---|---|---|---|---|---|
| C1 | Which chosen names does the code rename? | The name of a world, of a block, of a line rule and of a script. The operator added the rule and the script on 2026-12-26. | operator | no | no | yes |
| C2 | What do the types become? | `WorldId` becomes `WorldName`, `BadWorldId` becomes `BadWorldName`, and `BlockId` becomes `BlockName`. The module `world_id` of `mu-config` and the module `id` of `mu-core` get the word `name`. Each constant, macro, function and test helper that says id for such a name changes with them. | operator | no | no | yes |
| C3 | What do the API fields become? | `World.id`, `OutputChange.id`, `SizeChange.id` and `DescribedBlock.id` become `name`. `DescribedBlock.name` becomes `kind`. Each field keeps its number and its type. Each comment of the schema that says "id" for a name says "name". | operator | no | no | yes |
| C4 | What changes in the interface of the client model? | `WorldInfo.id` becomes `name`. `PaneKey.id`, which holds the name of a block, becomes `block`. The issue did not list `PaneKey`. | agent | no | no | yes |
| C5 | How do the keys of `mu layout block-list --json` change? | At once: the output holds `name` for the name of the block and `kind` for its kind, and no `id`. The change note says that a script which reads `id` or `name` must change. | operator | no | yes | yes |
| C6 | What does `mu world show` print for a script? | The key `name` in each entry of `scripts`. | operator | no | yes | yes |
| C7 | What does Lua get? | The table `mu.world` gets the key `name`. The key `id` stays and holds the name. The guide and the spec list both keys, and they call `id` the old key that a later version changes or removes. The change of the id of a world decides its end. | operator | no | yes | yes |
| C8 | Do the variables, the parameters and the comments change? | Yes. A variable, a parameter, a field and a comment that says id for a chosen name says name, or the word of the thing, such as `world` or `block`. A real id keeps its word: the journal id, the event id, the instance id, `PaneId`, `TabId` and the others. | operator | no | no | yes |
| C9 | Does `WorldKey` of `mu-config` change? | No. It is the key of an entry of `[world-layouts]`, a world or a game, and it holds no word `id`. The words "world key" of the journal belong to the change of the id of a world. | agent | no | no | yes |
| C10 | What happens to the field names of the logs and of the spans? | Nothing, because none says id for a name: a world is `mu.world`, and a script is `mu.script`. The decision page loses the line that lists them. | agent | no | no | yes |
| C11 | What does the decision page say after the change? | The part "The machine keys that keep `id`" goes. The page says that the code and each machine key say name for a chosen name, and it names the one old key, `mu.world.id`. | agent | no | yes | yes |
| C12 | Do the two older change notes that say "id" for a world name change? | No. The page `contributing/changelog.md` says that a merged note is a record in the words of its time. The new note says what changed. | agent | no | yes | yes |
| C13 | What does the change leave out? | Stored data, the bytes on the wire, the 56 scenario titles that say "id", the files of archived changes, and the id of a world, of a device and of a block. | operator | no | no | yes |
| C14 | One pull request or several for the code? | One pull request, with one commit for each step: the types, the API, the client model, the printed keys, Lua, the documentation. A rename that stops halfway leaves both words in the code. | agent | no | no | yes |

## Triggers

<!-- yes or no in each row. A no needs a reason -->

| trigger | answer | reason |
|---|---|---|
| stores | no | No file, no SQL column and no byte on the wire changes. The keys that change are in output that mu prints and never reads back (A2). |
| adds | no | It adds no dependency, no component and no pattern. It renames what exists. |
| hard | no | Each rename can be undone by another rename, and no stored data holds one of the words. |
| visible | yes |  |
| breaks | yes |  |

## Walkthrough

<!-- One real session of use from its first command, as a list, with each visible thing -->

1. The person runs `mu layout block-list default --json`. Each entry holds `"name": "main"` and `"kind": "output"`, and no key `id`.
2. The person runs `mu world show alpha/aria`. Each entry of `scripts` reads `name = "greet"`. A rule still prints as `[rules.<name>]`.
3. A script of the person reads `mu.world.name` and gets `alpha/aria`. An older script that reads `mu.world.id` gets `alpha/aria` too.
4. The person reads the guide of the configuration. The row `mu.world` lists `name`, and it calls `id` the old key.
5. The person opens the client. No text on the screen changes.
6. A client of the build before the change connects to a server of the new build. It lists the worlds and draws the layout as before, because each field keeps its number.
7. The person reads the changelog of the next version. One note under "Changed" names the new keys and says which script must change.

## Risks

<!-- R1, R2. The outcome is tested, designed-out or accepted -->

| id | risk | outcome | evidence |
|---|---|---|---|
| R1 | A script reads the key `name` of `mu layout block-list --json` for the kind of a block. After the change it gets the name of the block with no error. | accepted | The operator chose the switch at once on 2026-12-26 (C5). The change note names both keys. It is the only `--json` output, crates/mu-cli/src/layout_verb.rs:546, and no schema of it exists. |
| R2 | A Lua script of a person reads `mu.world.id`. | designed-out | C7: the key stays and holds the name. None of the 9 `.lua` files of the repository reads it. |
| R3 | Another change edits the same files while the rename is open, so each of about 150 files can conflict. | designed-out | K6. On 2026-12-26 issue #888 has no assignee, and the only open pull request is a dependency update. The first task takes the new `main`. The rename is mechanical, so the work can run again on a newer `main`. If another change starts, the work stops and the owner decides. |
| R4 | A variable or a comment keeps the word id for a name, because the compiler checks no word. | accepted | A3 covers each type, field and function. For the words, the last task searches the patterns of the inventory, such as `id: &str` and `let id`, and a reader checks each hit. A hit that the search misses stays until a reader reports it. |
| R5 | A client of another build reads the fields of the API wrong. | tested | A1. |

## Attack

<!-- The session attacks its own record. looked at names the rows and files that you read for the check. found is none, or ids of ## Objections -->

| check | looked at | found |
|---|---|---|
| premise | C2 to C7 against each struct that holds `id` beside `name` or `kind`: `BlockRow` at crates/mu-config/src/layout/block.rs:34, `Described` at crates/mu-config/src/layout/solve.rs:604, `LayoutCommand::BlockRename`, and `DescribedBlock` of the schema. No name is stored, so a rename, a move, a copy and a merge of a thing change nothing. | O1 |
| old-data | A2, K3. The journal, the device file, the presence file and the configuration files hold no key that the change renames. | none |
| evidence | A1 against crates/mu-proto/build.rs:8. A2 against crates/mu-cli/src/world.rs:689 and the two tests that it names. C1 and C5 against the two answers of the operator on 2026-12-26. C2, C3, C6 and C7 against the text of issue #904. | none |
| cells | C5, C6, C7, C11 and C12 have `notice: yes`. C4, C9, C10 and C14 are seen only by a person who reads the code. | none |
| undecided | The steps of the walkthrough, R1 to R5, and the parts of the inventory: the module `id` of `mu-core`, the test helpers, the proptest regression files, `spikes/native-log`, the page `decisions/concurrent-worlds.md`. | O2 |
| unasked | C4, C9, C10, C11 and C12 against the text of issue #904. | none |
| prior-art | The change adds nothing (trigger `adds`), so the record has no prior art. | none |
| contradiction | C7 against the requirement "A script knows its world and the origin of a line", which says "exactly these keys". C9 against the open point of #904 about `WorldKey`. K2 against C1. | none |

## Objections

<!-- O1, O2. What the attack found. A point that a builder can settle alone is no objection. against is a row id. The answer is fixed, refuted or accepted. shown is yes or no -->

| id | against | claim | answer | evidence | shown |
|---|---|---|---|---|---|
| O1 | C3 | `DescribedBlock` holds `id` and `name` today, and after the change it holds `name` and `kind`. A builder who renames one field at a time can leave the name of a block under `kind`, or the kind under `name`, and each test that reads only one of them still passes. | fixed | The design asks for one test that reads both keys of one entry: the block `main` of the layout `default` has the name `main` and the kind `output`, so the two values differ. crates/mu-cli/tests/layout.rs:1458 reads only `id` today. | no |
| O2 | C2 | `spikes/native-log` uses `mu_core::WorldId` and is outside the workspace, so the build of the workspace does not show that the rename broke it. | fixed | The tasks rename the use in `spikes/native-log/src/bin/nlog.rs` and build the spike one time. | no |

## Not yet specified

- The new names of the fields of `BlockRow`, which holds `kind`, `name` (the word of the block in a sentence) and `id` (the default name) today.
- The names of the two parameters where a function takes an old name and a new name, such as `block-rename`.
- The new file names of the modules `world_id` and `id`.
- The end of `mu.world.id`. The change of the id of a world decides it.
