---
name: output-worlds
mode: short
status: adopted
recall: done
---
# Exploration: output-worlds

## Problem

Question: How does the table of an output name a set of worlds, in place of the two cases of today (the current world, or every world with `all_worlds = true`), and how does a layout file of 0.1.0 with `all_worlds` move to the new form?

Why: A player with four worlds cannot make one pane for the channels of two of them (#543). The owner wants the change before output-groups (#542), whose tabs of a person each belong to one world.

If nothing is done: A pane shows one world or every world. A second screen for a chosen set of worlds needs one layout for each world.

- K1: `all_worlds` goes away with no alias and no warning period, and the BREAKING mark stays (owner, comments of 2026-12-14 on #543).
- K2: A step of the configuration migration writes `worlds = ["*"]` in place of `all_worlds = true`. `mu migrate --apply` and `mu doctor --fix` run it. The player does not edit the file by hand (owner, comment of 2026-12-14 on #543).
- K3: The step is code of the project in the form of doctor, with `toml_edit` (owner exception to rule emdksk4pxe, design D6 of doctor).
- K4: A screen rule goes to mu-model, and the terminal client only draws (engram k8z6psssy9).
- K5: The implementation starts after command-names (#691) merges, and uses its names: `/output-set`, `mu layout output-set`, `worlds current`, "the current world".
- K6: The change keeps open the tabs of a person in output-groups (#542): each line of a pane of several worlds keeps its world.

## Assumptions

| id | assumption | if false | status | evidence | memory |
|---|---|---|---|---|---|
| A1 | No good layout file of 0.1.0 has `all_worlds` in the table `main`, because the check refuses it | The step could turn a file that loaded into one that does not | tested | `crates/mu-config/src/layout/table.rs:199` refuses `outputs.main.all_worlds` | none: a fact of the code, which the code holds |
| A2 | The client and the server run the same build in normal use, and `mu doctor` reports a server of another build | A mismatch of the API fields goes unseen | tested | `crates/mu-cli/src/doctor_verb.rs:427` prints `runs another build than this mu: run mu server restart` | none: a fact of the code, which the code holds |
| A3 | The glob of `wildmatch`, which `show` uses, lets `*` match a `/`, so `*` matches every world id | `alpha*` does not match `alpha/aria`, and the spec needs another rule | tested | The source of wildmatch 2.7.0 in the cargo registry has no special case for `/`, and a task reads the docs again | none: a fact of a library, which the design records |
| A4 | A line goes to a pane only through the layout of its own world, as the requirement "A world sends a line by its own layout" says | A pane of a set of worlds needs the layouts of every world at each line | tested | `route` in `crates/mu-model/src/state.rs:722` reads `layouts.of(world)` | none: a rule of the spec client-layout |

## Choices

| id | question | answer | decided | hard | notice | shown |
|---|---|---|---|---|---|---|
| C1 | What does the step do with `all_worlds = false`? | It drops the line, so the output follows the current world as before | operator | yes | no | yes |
| C2 | Which value form do `/output-set <id> worlds` and `mu layout output-set --worlds` take? | A list of patterns, split by spaces or commas as `show` is. `current` removes the field, and `all` stays as the short form of `*` | operator | yes | yes | yes |
| C3 | Is the change of the API fields BREAKING, with no alias? | Yes. `OutputTable.worlds` and `OutputChange.worlds` replace `all_worlds`, whose numbers and name are reserved. No version check is added | operator | yes | no | yes |
| C4 | What does a client show for a layout file with `all_worlds` before the migration? | As doctor gives it: the file is bad and skipped, the server, `mu layout list` and `mu doctor` name the step and `mu migrate --apply`, and the client shows that no good layout has the name and uses `default` or the next choice. Nothing is added | operator | no | yes | yes |
| C5 | The name of the step | `output-worlds`, the name of the change, as command-names does | operator | yes | no | yes |
| C6 | Must a pattern with no `*` and no `?` be a world id? | Yes. `alpha` is refused, because it can never match an id of the form `<game>/<character>` | operator | no | yes | yes |
| C7 | Which output with `worlds` counts as the output of the notices of a layout? | Only one whose list holds `*` | operator | no | yes | yes |
| C8 | Which panes does an output with `worlds` make? | One pane for each id and pattern list, shared by every world whose layout has that output with that list, as an output of all worlds is one shared pane today | agent | no | no | yes |
| C9 | Does a notice of no world show in an output with `worlds`? | Yes, whatever the patterns, as in an output of all worlds today, with the owner `client` | agent | no | yes | yes |
| C10 | What does the step do with `all_worlds` in the table `main`, or with a table that has both `all_worlds` and `worlds`? | It drops `all_worlds` from `main` whatever its value, and it keeps a `worlds` that the table has and drops `all_worlds`. A value that is no boolean is no old form | agent | no | no | yes |
| C11 | The limits of a world pattern | At most 32 patterns and at least 1, each of at most 129 characters (the length of the longest world id), of the lower-case letters, the digits, `-`, `/`, `*` and `?`, turned to lower case | agent | no | yes | yes |
| C12 | Does a pane with `worlds` show the prompt of a world? | No, as a pane of all worlds does not today, because the pane is shared | agent | no | no | yes |
| C13 | A window or a client that stays on one world, a set of worlds for `tabs` or the statusline, the tabs of #542 and a reply | Not in this change, as the proposal says | operator | no | no | yes |

## Triggers

| trigger | answer | reason |
|---|---|---|
| stores | yes | A layout file gets the key `worlds`, and the step stores its name in each copy `<file>.before-output-worlds` |
| adds | no | `wildmatch`, `toml_edit`, the `Step` of doctor and the pattern lists of `show` exist |
| hard | yes | The step name never changes after a release, and the removal of a field and of the API fields has no alias |
| visible | yes | The player writes the new key, and the commands take a new value |
| breaks | yes | `all_worlds` stops to load, and `OutputTable.all_worlds` leaves the API |

## Options

| choice | option | depends on | source |
|---|---|---|---|
| C1 | Drop the line | A4 | the answer of the operator |
| C1 | Leave the file bad, for a hand edit | none | the answer of the operator |
| C2 | A list, with `all` and `current` | A3 | the answer of the operator |
| C2 | A list and `-`, as `/quiet-set` | A3 | the answer of the operator |
| C3 | BREAKING, with reserved fields | A2 | the answer of the operator |
| C3 | Both fields for one release | none | the answer of the operator |
| C5 | `output-worlds` | none | the step `command-names` of #691 |
| C5 | `all-worlds` | none | the answer of the operator |

## Stored names

| id | name | renamed | moved | copied | merged | made again |
|---|---|---|---|---|---|---|
| N1 | The key `worlds` of `[outputs.<id>]` in a layout file | not supported: a later rename needs a step of its own | the table moves with its id, as `show` does | a copy of the layout copies the key | not supported: a layout holds one table for each id | a table made again by `/output-set` writes the key again |
| N2 | The step name `output-worlds`, in each copy `<file>.before-output-worlds` | not supported: a shipped step keeps its name | the copy stays beside its file | the restore reads the copy only beside its own file | not supported: one copy for each file and step | a second run keeps a copy with equal bytes and refuses one with other bytes |
| N3 | The proto fields `OutputTable.worlds` and `OutputChange.worlds` | not supported: a rename keeps the field number | not supported: a field stays in its message | not supported: one field in each message | not supported: no field joins another | the reserved numbers of `all_worlds` are never used again |

## Walkthrough

1. The player updates mu. `clients/layouts/second.toml` holds `[outputs.chat]` with `all_worlds = true`.
2. The server starts. Its notice reads `clients/layouts/second.toml: ... all_worlds ... old form, step output-worlds: run mu migrate --apply`. The client of the device `side` shows `layout: no good layout is named second, so the layout is default`.
3. `mu doctor` prints a problem line for the file with the same tail.
4. `mu migrate` prints the plan: the file and the step `output-worlds`. `mu migrate --apply` writes `worlds = ["*"]` and leaves `second.toml.before-output-worlds`.
5. The client gets the new configuration, and the pane `chat` shows the lines of every world, each after its world id.
6. The player runs `/output-set chat worlds alpha/* beta/bryn`. The pane now shows `alpha/aria: ...` and `beta/bryn: ...`, and no line of `gamma/gil`. A line of a stream of `gamma/gil` that no other output shows gives the notice of a stream with no output.
7. `/output-set chat worlds current` removes the field, and the pane follows the current world again.

## Risks

| id | risk | outcome | evidence |
|---|---|---|---|
| R1 | A player does not run the migration, and the layout falls back to `default` | accepted | C4: the operator chose the behavior of doctor with no new hint in the client |
| R2 | A client of the new build on a server of the old build ignores a field | accepted | C3, and A2: `mu doctor` reports the other build |
| R3 | The step turns a file into one that does not load, and the whole run fails | designed-out | C10 and A1: the step drops `all_worlds` from `main`, and the run checks the new text before it writes (doctor D7) |
| R4 | Two layouts with the same output id and different lists mix their worlds in one pane | designed-out | C8: the key of a shared pane holds its list |

## Attack

| check | looked at | found |
|---|---|---|
| premise | C8, C9, A4, `route` in `crates/mu-model/src/state.rs` | none |
| old-data | K2, C1, C10, A1, doctor design D7 and D9 | none |
| evidence | A1 to A4 against the cited lines, and C1 to C7 against the answers of the operator in this session | none |
| cells | C4 notice yes, C8 and C12 notice no: a player meets them only with two layouts that share an id, or a prompt in a shared pane | none |
| undecided | walkthrough step 6, the notice of a stream that the list leaves out: the proposal decides it | none |
| unasked | C9, C12: both keep the behavior of today for a shared pane | none |
| prior-art | no section, adds is no | none |
| contradiction | C7 against the proposal line that a world in focus gets no special place: C7 limits only the check of the notices output | none |

## Objections

None.

## Not yet specified

None.
