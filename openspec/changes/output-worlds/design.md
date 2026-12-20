# Design

## Context

See proposal.md for the reason, and clarify.md and explore.md for the answers of the owner.

Today the table of an output holds `all_worlds: bool` in three places of `crates/mu-config/src/layout/table.rs`: `OutputTable`, the file form `TableFile` and the change `TableChange`. The client core turns it into the owner of a pane: `Owner::of_output` in `crates/mu-model/src/key.rs` gives `Owner::All` for such an output, so every world shares one pane `(All, id)`. `route` in `crates/mu-model/src/state.rs` sends a line of a world to the outputs of the layout of that world, and only a pane with the key `Owner::All` keeps the owner of a line (`crates/mu-model/src/state/lines.rs`). If `Look.all_worlds` is set, the terminal client draws the owner before a line (`crates/mu-tui/src/window.rs`). `portal.proto` carries the field in `OutputTable` (field 3) and `OutputChange` (field 4). `/output <id> worlds all|focus` (`crates/mu-model/src/layouts.rs`) and `mu layout output --worlds all|focus` (`crates/mu-cli/src/layout_verb.rs`) set it.

The change doctor (#256) shipped the list `STEPS` of configuration steps in `crates/mu-server/src/migrate.rs`, empty, and the notice of an old form (its D9). The change command-names (#691) is planned and approved, and another session builds it now on the branch `feat/command-names`. It renames `/output` to `/output-set`, `mu layout output` to `mu layout output-set` and `worlds focus` to `worlds current`, and it adds the first step `command-names`. It is not on `main` at the time of this plan. This plan reads its artifacts in `openspec/changes/archive/2026-12-20-command-names/` and assumes that they merge as they are.

## Goals / Non-Goals

**Goals:**

- One list type for the world patterns, with the glob of `show`, checked in `mu-config` and read by every caller.
- The owner of a pane that names its list, so that two outputs with the same id and different lists never share a pane.
- The step `output-worlds` in the form of doctor, and its binary tests.

**Non-Goals:**

- A version check between a client and a server (clarify Q3).
- A hint to migrate in the client (clarify Q4).
- A change of the rule that a line goes to a pane only through the layout of its own world.

## Decisions

### D1: The order of the work

The implementation starts after command-names merges, on a branch from the `main` of that time. The deltas of this change are written on the text of the command-names deltas: the requirements `The output-set command changes the table of an output`, `Keys change the current world` and `EditLayout changes one line of a layout` exist only after command-names archives. So `openspec validate output-worlds --strict` passes now with an info line for each such header, and the archive of this change comes after the archive of command-names. If command-names changes one of those requirements before it merges, task 1.1 copies the new text into the delta of this change.

### D2: A list of world patterns in mu-config

A new type `WorldPatterns` in `crates/mu-config/src/world_id.rs` holds at least 1 and at most `stream::PATTERNS_MAX` (32) patterns, the limit that `Patterns` uses. Each `WorldPattern` keeps its text in lower case and a `wildmatch::WildMatch`, as `Pattern` of `crates/mu-config/src/stream.rs` does. A pattern holds at most `WORLD_KEY_MAX` (129) characters, the length of the longest world id, and only `a` to `z`, `0` to `9`, `-`, `/`, `*` and `?`. A pattern with no `*` and no `?` must parse as a `WorldId` (explore C6). `matches(&str)` takes the id of a world.

`WorldPatterns::read(text)` and `Patterns::read` split a typed value on spaces and commas with one shared function of `stream.rs`, so the two lists split a value the same way. Only the check of each pattern differs. A function `worlds_value(text)` gives the change of a typed value: `all` is the list `["*"]`, `current` removes the field, an empty text is an error, and any other text is a list. `/output-set` and `mu layout output-set` both call it, so the two forms cannot drift.

`OutputTable.all_worlds` becomes `worlds: Option<WorldPatterns>`. `TableFile` gets `worlds: Option<Vec<String>>`, and `all_worlds` leaves it. Because `TableFile` has `deny_unknown_fields`, a file with `all_worlds` gives the error of an unknown field that names it, and the store adds the tail of the old form (doctor D9). `TableChange.all_worlds` becomes `worlds: Option<Option<WorldPatterns>>`: none keeps the field, `Some(None)` removes it, and `Some(Some(list))` sets it. The text of a table writes `worlds = [...]` after `omit`.

Alternative: reuse `Patterns` of the streams. Its characters exclude `/`, and its rules (no digit first, no word of the sentences) are rules of a stream name. A second small type keeps both sets of rules plain.

### D3: The checks of a table

The check of the tables (`check` in `crates/mu-config/src/layout/table.rs`) refuses `worlds` in the table of `main`, with the field `outputs.main.worlds`. Each layout keeps an output of the notices. If an output with `worlds` has no pattern `*` in its list, that check does not count it (clarify Q5). The client refuses a change that breaks it, because each change of the layout passes the same check.

### D4: The owner of a pane

`Owner::All` of `crates/mu-model/src/edge.rs` becomes `Owner::Worlds(Vec<String>)`, the list of the table in its text form. `Owner::of_output(table, world)` gives `Worlds` for a table with `worlds`, and the owner of the world for any other. So the key of a shared pane is the pair of the list and the id. Two layouts with the same id and the same list share a pane, as two layouts with `all_worlds` on the same id do today. Two different lists give two panes (explore C8). `Owner` is a plain enum with a `Vec<String>`, so a later UniFFI binding can still carry it.

### D5: Where a line goes

`Layout::showing` and `Layout::unshown` of `crates/mu-config/src/layout/mod.rs` take the world of the line too. If no pattern of an output with `worlds` matches the id of the world of a line, the output does not take the line. It takes a line of no world (a notice of the client with the owner `client`) whatever its patterns (explore C9). `route` keeps the layout of the world of the line, so the requirement "A world sends a line by its own layout" holds. A stream that no output takes for that world is in the list of the notice of a stream with no output, so the notice names the world that lost the line.

A pane with an owner `Worlds` keeps the owner of each line, and shows no prompt, as a pane with `All` does today (explore C12). The core gives a line of no world in such a pane the owner `client`. So each line of a shared pane has an owner. No world id can be `client`, because a world id holds a `/`.

### D6: The terminal client draws the owner of a line

`Look.all_worlds` of `crates/mu-tui/src/window.rs` goes away. The core gives an owner to each line of a shared pane, and `client` to a line of no world there (D5), and no owner to a line of any other pane. So if a line has an owner, the window draws the dim owner prefix, and a notice of the client keeps its prefix `client: `. So the rule of the prefix stays in mu-model, and the terminal client only draws it.

### D7: The API

`OutputTable` gets `repeated string worlds = 4`, and field 3 and the name `all_worlds` are reserved. `OutputChange` gets `PatternList worlds = 5`, and field 4 and the name `all_worlds` are reserved. An absent `worlds` in a change keeps the field, an empty list removes it, and any other list replaces it, as `show` does. `crates/mu-model/src/plan.rs` and the three places in `crates/mu-server/src/service.rs` map the field. A side that does not know the field ignores it (clarify Q3), and `mu doctor` reports a server of another build.

### D8: The commands

`table_change` of `crates/mu-model/src/layouts.rs` takes `worlds <value>` through `worlds_value`. With no value, the command is refused with a warning that names `worlds`. `mu layout output-set --worlds` becomes a text flag, which calls `worlds_value` and sends the list in `OutputChange.worlds`. A bad pattern exits with status 1 and names it, as a bad `--show` does. So `--worlds focus` exits with status 1, because `focus` is no world id, and the scenario of command-names that expects status 2 changes with this change. An empty value exits with status 1 and names `--worlds`. The description of the argument of `output-set` in the shared entries of `crates/mu-model/src/commands.rs` names the three forms.

### D9: The step output-worlds

The step goes at the end of `STEPS`, after `command-names`, with `kind: FileKind::Layout`.

- `find` gives true for a file with a table of `outputs` that holds `all_worlds` with a boolean value. A value of another type is no old form, and the file stays bad with the reason of today.
- `apply` visits each table of `outputs`, as a table or an inline table. For `main`, it removes `all_worlds` whatever its value, because 0.1.0 refused it there (explore C10). For a table that has `worlds`, it removes `all_worlds` and keeps `worlds`. Else `true` becomes `worlds = ["*"]` at the same place with the same comments, and `false` is removed.
- `sample` is a layout file with a comment, a table with `all_worlds = true`, a table with `all_worlds = false`, an inline table of `outputs` with `all_worlds = true`, and `[outputs.main]` with `all_worlds = false`.

The rules of stored data (contributing/stored-data):

1. The old format is a table with `all_worlds = true` or `false`. The new format is a table with `worlds = ["*"]`, or no field. Each value has its place in the list above, and no value is lost: `false` and the field of `main` meant "the current world", which a table with no `worlds` means.
2. The library is `toml_edit`, the exception of the owner for configuration files.
3. The journal does not change. The copy of the layout file is `<file>.before-output-worlds`, beside the file.
4. The test with old data is `the_sample_of_output_worlds_loads` in `crates/mu-server/tests/config_migration.rs`, which migrates the sample and loads the result, and the binary tests of task 6.2.

### D10: Docs

The guide of the layouts replaces the row of `all_worlds` in the table of the fields with `worlds`, and its part on an output of all worlds with a part on a set of worlds: the patterns, the owner prefix, the pane that the list shares, the notices output and the migration. The command reference of command-names gets the three forms of `worlds`. The guide `doctor.md` names the step `output-worlds` as an example of a step and of its copy. The decision page of the layout model gets the field `worlds`. A task reads the glossary entry of an output. If it names `all_worlds`, the task changes it. The change adds and renames no command or verb and no word of the dictionary, so the decision page Command names does not change. No page names an issue.

### D11: Telemetry

The change adds no entry point, exit point or seam. The step runs inside the span `config.migration` of doctor, so it needs no span of its own.

## Risks / Trade-offs

- [A player updates and does not run the migration] → The layout file is skipped, and the screen uses the next choice or `default`. The notices of the server, `mu layout list` and `mu doctor` name the step. The owner accepted this (clarify Q4).
- [A client and a server of two builds] → A field of the other build is ignored. `mu doctor` reports the other build (clarify Q3).
- [command-names changes a requirement that this change modifies] → Task 1.1 compares the deltas with the merged text before the work.
- [Two layouts with one id and two lists] → Two panes, by D4. A player who wants one pane uses one list.

## Migration Plan

1. command-names merges, with the step `command-names`.
2. One pull request adds `worlds`, the step `output-worlds`, the API fields, the commands, the tests and the docs.
3. A player runs `mu migrate --apply` or `mu doctor --fix` once. `mu migrate --restore --apply` puts the old bytes back.

Rollback: an older build does not read `worlds`, and the project supports no downgrade.

## Open Questions

None.

## Requirement map

| Requirement | Decision |
|---|---|
| An output can show the streams of a set of worlds | D2, D4, D5 |
| A line in an output of a set of worlds names its owner | D4, D5, D6 |
| A world sends a line by its own layout | D4, D5 |
| A line shows in each output that matches it | D5 |
| The tables of a layout are checked | D2, D9 |
| At most one output is the main output | D3 |
| The pane of a world | D4 |
| A place changes no table | D2 |
| A bad list of worlds is refused | D2 |
| An output of a set of worlds keeps the notices only with the pattern of every world | D3 |
| The output-set command changes the table of an output | D2, D8 |
| The output-set command takes a list of worlds | D2, D8 |
| EditLayout changes one line of a layout | D7, D8 |
| The table of an output in the API carries its worlds | D7 |
| The flag worlds of mu layout output-set takes the value of the command | D2, D8 |
| The verbs of mu layout and mu world take the names of the client commands | D8 |
| The step output-worlds moves all_worlds to worlds | D9 |
| The built binary migrates an old layout file | D9 |
| No line has the mark of a notice | D6 |
| Keys change the current world | D5, D6 |
| The echo of a send is in the stream sent | D5, D6 |
| A line has a kind and no part of the theme | D4, D6 |

## Reuse

- `WorldPatterns` and `WorldPattern` in `crates/mu-config/src/world_id.rs` follow `Pattern` and `Patterns` of `crates/mu-config/src/stream.rs`, with the crate `wildmatch` that `show` uses, the limit `PATTERNS_MAX` and the split function of that file, and the id rules and `WORLD_KEY_MAX` of `WorldId`.
- The field and its checks follow `show` and `omit` in `crates/mu-config/src/layout/table.rs` and `crates/mu-config/src/layout/mod.rs`.
- The owner of a pane follows `Owner::All` in `crates/mu-model/src/edge.rs` and `crates/mu-model/src/key.rs`.
- The command follows `table_change` in `crates/mu-model/src/layouts.rs`, and the verb follows `output_change` in `crates/mu-cli/src/layout_verb.rs`.
- The API fields follow `show` and `omit` of `OutputTable` and `OutputChange` in `crates/mu-proto/proto/mu/v1/portal.proto`, and the reserved field of `NewLogin` in the same file.
- The step follows the `Step` form and the test steps of `crates/mu-server/src/migrate.rs` and `crates/mu-server/tests/config_migration.rs`, with `toml_edit`.
- The binary tests follow `crates/mu-cli/tests/migrate.rs` and `crates/mu-cli/tests/doctor.rs`, each with its own `MU_CONFIG`, as `server_with_config` in `crates/mu-cli/tests/client_library.rs` does.

## Invariants

- I1: A pane whose owner is `Worlds` holds the list of the table that made it, and a pane of one world never gets a line of another world. Enforced: `crates/mu-model/src/key.rs` and `crates/mu-model/src/state/lines.rs`. Test: `two_lists_for_one_id` in `crates/mu-cli/tests/client.rs`.
- I2: A pattern with no wildcard is a world id, and each pattern holds at most 129 characters. Enforced: `crates/mu-config/src/world_id.rs`. Test: `a_game_name_with_no_wildcard` and `a_pattern_of_130_characters` in `crates/mu-config/tests/layout.rs`, and the property test `world_patterns_round_trip` in `crates/mu-config/src/world_id.rs`.
- I3: The step `output-worlds` comes after `command-names` in `STEPS`, gives the same text twice, and its sample loads after the step. Enforced: `crates/mu-server/src/migrate.rs`. Test: the unit tests `the_names_of_the_steps` and `the_steps_give_the_same_text_twice` on `STEPS`, the new unit test `output_worlds_follows_command_names`, and `the_sample_of_output_worlds_loads` in `crates/mu-server/tests/config_migration.rs`.
- I4: `/output-set` and `mu layout output-set` read a value of `worlds` with one function. Enforced: `worlds_value` in `crates/mu-config/src/world_id.rs`. Test: `a_list_of_worlds` in `crates/mu-tui/tests/update.rs` and `a_list_of_worlds_from_the_command_line` in `crates/mu-cli/tests/layout.rs`.
- I5: The API holds no field `all_worlds`, and its numbers are reserved. Enforced: `crates/mu-proto/proto/mu/v1/portal.proto`. Test: none: the build of the generated code fails on a reused number, and review holds the reserved lines.

## Not covered

- A layout file with `all_worlds` that is bad for a second reason. The step runs, the check of the new text fails, and the run of doctor fails with that reason (doctor D7). The player fixes the other reason first.
- A value of `all_worlds` that is no boolean. It was never good, so it is no old form, and the file stays bad with the reason of an unknown field.
- A line of a world whose layout has no output with the list, while the current world shows a pane of that list (the requirement "A world sends a line by its own layout").
- The order of the patterns in the key of a pane. Two lists with the same patterns in another order give two panes. A player writes one list in one order.
- A client of one build on a server of another build (clarify Q3).
