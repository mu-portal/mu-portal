---
name: rename-layouts
mode: short
status: adopted
recall: done
---
# Exploration: rename-layouts

## Problem

Question: How does a rename of a world change the layout files that name the world, and what does the person see of it?

Why: A pattern of a list `worlds` with no `*` and no `?` is a whole world name. After a rename it still names the old world, so the output shows no line of the renamed world. Issue #923 tracks the work.

If nothing is done: A person must find and edit each layout file by hand after each rename, and nothing tells the person.

- K1: A configuration file keeps the name of a world, and a rename changes the name in each configuration file that holds it. (issue #923, decisions/ids-and-names.md)
- K2: A rename rewrites each pattern of a list `worlds` that is exactly the old name, in each layout file. A pattern with `*` or `?` stays. (issue #923, Ask 1)
- K3: The step has an undo. A layout file that does not load refuses the rename before the first write. (issue #923, Ask 2)
- K4: A layout file keeps its name. (issue #923, Ask 3)
- K5: No comment of a layout file is dropped without a decision of the operator. (the task of 2026-12-29)
- K6: No new format of stored data. (the task of 2026-12-29)
- K7: #906 edits configuration files that hold the name of a device next. A helper that edits each file with a name must serve it too. (the task of 2026-12-29)
- K8: Other agents edit `crates/mu-tui`, `crates/mu-model` and `crates/mu-config/src/default-keys.toml` now. (the task of 2026-12-29)

## Assumptions

<!-- A1, A2. The status is open, tested, accepted or broken. The memory is the id of the engram record, or none: <reason> -->

| id | assumption | if false | status | evidence | memory |
|---|---|---|---|---|---|
| A1 | The rename can edit the text of a layout file in place and keep each comment | The file is written from the model, which drops comments | tested | `move_key` and `with_secret` in crates/mu-server/src/write.rs, and the step `output-worlds` in crates/mu-server/src/migrate/output_worlds.rs, edit files with `toml_edit` in this way. A save of a layout writes `Layout::file_text`, which holds no comment | none: the code holds it |
| A2 | The existing rules cover a client that edits the layout at that moment | The change needs a rule of its own for unsaved changes | tested | openspec/specs/layout-editing/spec.md, "A new configuration ends an edit of the layout" and "A change of an older layout is not saved"; crates/mu-model/src/configure.rs, `apply` drops the edit; crates/mu-server/src/store.rs, `put_layout` compares the version of the file | none: the specs hold it |
| A3 | A running client keeps the lines of a pane whose list `worlds` changes | The pane starts empty after the rename, until the client starts again | broken | A throwaway test in crates/mu-model/tests, run on 2026-12-29 and removed: the pane of `["alpha/aria", "beta/bryn"]` with two lines stays under its old list, and the pane of the new list holds only later lines. The key of a shared pane is its list (`Owner::Worlds`) | none: the code holds it |
| A4 | mu compares a pattern in lower case, so `Alpha/Aria` in a file is the world `alpha/aria` | The edit misses a pattern with an upper-case letter | tested | crates/mu-config/src/world_name.rs, `WorldPattern::new` | none: the code holds it |
| A5 | Only layout files and the keys of `[world-layouts]` hold the name of a world under `clients/` | Another place keeps the old name | broken | A key binding can hold it since #998, such as `world-switch alpha/aria`. docs guides/configuration.md, "Rename a world", says that a rename does not change it | none: the guide holds it |

## Choices

<!-- C1, C2. A thing that the change leaves out is a choice too. decided is operator or agent. hard (hard to undo), notice (the operator notices it in use) and shown (the operator saw it) are yes or no -->

| id | question | answer | decided | hard | notice | shown |
|---|---|---|---|---|---|---|
| C1 | How does the rename write a layout file? | It edits the text in place with `toml_edit` and replaces only the pattern, so each comment and each line stays | agent | no | yes | yes |
| C2 | What happens to a client that edits the layout at that moment? | Nothing new. The edit ends with no save and a line says so, and a save from the old version is refused | agent | no | yes | yes |
| C3 | Does the rename say that a pattern with `*` or `?` no longer matches the world? | Yes. One line on stderr for each such output, with the file, the output and the pattern. The exit status stays 0. No line if another pattern of the list matches the new name. The answer of the API gets one new field | operator | no | yes | yes |
| C4 | What happens to the pane of a changed list in a running client? | It starts empty until the client starts again. The guide states the limit, and a follow-up issue makes the pane keep its lines after #997 | operator | no | yes | yes |
| C5 | Does the rename change a key binding that names the world? | Not in this change. A follow-up issue holds it, and the guide keeps its sentence | operator | no | yes | yes |
| C6 | Which layout file refuses a rename? | Each file under `clients/layouts/` that does not load, also one that no client uses. The error names the file | operator | no | yes | yes |
| C7 | What does the rename do with a layout file that somebody changed after the check of the rename? | The step fails and the undo runs, so the change of the person stays | agent | no | no | no |
| C8 | Does the version of a changed layout stay in the chain of the steps that the server keeps? | Yes. The rename keeps one step with no block rename for each layout that it changed, so a client still follows a later rename of a block | agent | no | no | no |

## Triggers

<!-- yes or no in each row. A no needs a reason -->

| trigger | answer | reason |
|---|---|---|
| stores | yes | The rename writes the name of a world into layout files |
| adds | no | `toml_edit` is in the workspace, and the rename has steps with an undo |
| hard | no | The files stay text files that a person can edit, and the format stays |
| visible | yes | A renamed world stays in its outputs, and the verb can print a notice |
| breaks | yes | The pane of a changed list starts empty in a running client (A3) |

## Stored names

| id | name | renamed | moved | copied | merged | made again |
|---|---|---|---|---|---|---|
| N1 | The name of a world as a pattern of a list `worlds` of a layout file | This change rewrites it (K2) | A rename into another game is the same verb | A copied layout file holds the same name, and the rename edits each file | not supported: no verb joins two worlds | A world that is added again with the old name is not in the list after a rename, because the list names the renamed world |

## Walkthrough

1. Sean has `clients/layouts/two.toml` with a comment and `[outputs.comms]` with `worlds = ["alpha/aria", "beta/bryn"]`, and `clients/layouts/game.toml` with `[outputs.pages]` and `worlds = ["alpha/*"]`. The world `alpha/aria` is disconnected.
2. He runs `mu world rename alpha/aria gamma/gil`. The game `gamma` has a game file with the same connection. stdout is `alpha/aria: renamed to gamma/gil`.
3. stderr is `mu world: warning: clients/layouts/game.toml: outputs.pages.worlds: alpha/aria matched "alpha/*", and gamma/gil matches no pattern, so this output no longer shows the world`. The exit status is 0 (C3).
4. `two.toml` holds `worlds = ["gamma/gil", "beta/bryn"]` and its comment (C1).
5. An attached client shows the tab `gamma/gil`. Its pane `comms` starts empty, and the next line of each of the two worlds shows there (C4). After a restart of the client, the pane shows the lines of the journal again.
6. Another day, `clients/layouts/old.toml` holds `all_worlds = true`. The rename changes nothing. The error names the file, the field and `mu migrate --apply` (C6).

## Risks

| id | risk | outcome | evidence |
|---|---|---|---|
| R1 | A rename fails halfway, and a layout file names a world that does not exist | designed-out | K3: the step has an undo that writes the old text again, and a test makes the journal refuse the rename |
| R2 | The rename writes over a change that a person made in the file while the server read the password | designed-out | C7: the step compares the file with the text of the check before it writes |
| R3 | The pane of a changed list is empty in a running client | accepted | C4: the operator chose the follow-up issue on 2026-12-29 |
| R4 | A broken layout file that nobody uses blocks each rename | accepted | C6, K3: the issue states the rule, and the operator saw the effect on 2026-12-29 |
| R5 | #906 must undo a part of this change | designed-out | The type of a planned file edit, its write and its undo take any file under the configuration directory, and only the edit of `worlds` knows a world |

## Attack

| check | looked at | found |
|---|---|---|
| premise | A1 to A5, C1 to C8, N1 | none |
| old-data | C6, `crates/mu-server/src/migrate/output_worlds.rs`: a file with the old field `all_worlds` does not load, so the rename refuses it and names the step of the migration | none |
| evidence | A1, A2 and A4 against the named code, A3 against the run of the throwaway test, C3 to C5 against the three answers of 2026-12-29, C6 against issue #923 and the text shown to the operator | none |
| cells | C1 to C8. C7 and C8 show nothing to a person in a rename that works | none |
| undecided | The six steps of the walkthrough, R1 to R5, a list that holds the old and the new name | O1 |
| unasked | C3, C7 and C8 against issue #923. C3 is an open point of the issue | none |
| prior-art | No search ran, because the change adds nothing | none |
| contradiction | K1 against C5, K2 against C3, K8 against C4 | O2 |

## Objections

| id | against | claim | answer | evidence | shown |
|---|---|---|---|---|---|
| O1 | C1 | A list that holds the old name and the new name of an earlier world holds the new name two times after the rename | accepted | The file still loads, and a pattern that is there two times matches as one. A removal could drop a comment (K5) | no |
| O2 | C5 | K1 says that a rename changes each configuration file that holds the name, and a key binding keeps it | accepted | The operator chose a follow-up issue on 2026-12-29. The guide states the exception until then | yes |

## Not yet specified

None.
