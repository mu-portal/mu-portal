# Design

## Context

See `proposal.md` for the reason. The code is merged, so this design states how the spec and the tests describe it.

- `rename_in_keys` in `crates/mu-server/src/write.rs` reads the text of a client layer file and changes the bindings in `[keys]`. It changes a binding only if `world_of_binding` in `crates/mu-config/src/layer.rs` gives the old name.
- `world_of_binding` gives the argument of an entry in the list `WORLD_ENTRIES` of `crates/mu-config/src/entries.rs`, and nothing for each other entry.
- `renamed_layer` in `crates/mu-server/src/store/rename.rs` puts the layout entry and the bindings of one file into one edit.

## Goals / Non-Goals

**Goals:**

- The spec states what a rename does to each key binding, with the names of the entries.
- A test of the `mu` binary decides each new scenario.

**Non-Goals:**

- A change of the code under `src/`.

## Decisions

### D1: The bindings get a requirement of their own

The requirement of the layout entries gets only an exception for the bindings, and a new requirement holds the rule. The check `openspec validate --specs --strict` accepts at most 500 characters for the description of a requirement. The description of the layout entries has 489 characters with the exception, so the rule does not fit into it. The alternative is a shorter description of the layout entries, but that changes words that are correct today.

### D2: The requirement names the four entries

The requirement names `world-switch`, `world-connect`, `world-disconnect` and `players-refresh`, and it says that a binding of `output-set` keeps the old name. So the reader needs no list from the code. The alternative is the text "each entry that takes a world", which the reader cannot decide without the registry of the client. A new entry that the rename changes then needs a change of this requirement. The list of the code can miss an entry. The entry `draft-list` takes the name of a world or `*`, but the list does not hold it, so a rename keeps its binding. The test `the_world_entries_are_the_ones_that_take_a_world` passes, because it does not count that kind of argument. Issue #1114 tracks the defect and a list that cannot miss an entry.

### D3: One new test runs two scenarios through the binary

The scenario "A binding in each client layer file" has a test of the binary. The scenarios "Each entry that takes a world" and "A binding that stays" have only tests of the function `rename_in_keys`. One new test, `only_a_binding_of_the_world_gets_the_new_name`, runs `mu world rename` for the two scenarios. The tests of the function stay, because they also cover the forms of the table.

### D4: What enforces the rules, and the telemetry

The tests in `tasks.md` enforce the two requirements. The change adds no entry point, no exit point and no seam, so it adds no span and no metric. It changes no format of stored data, so it needs no migration. It relies on no new fact about a tool of a third party.

## Risks / Trade-offs

- [Another change edits the same spec file near the requirement of the undo] → This change edits one line of another requirement and adds a requirement, so the two edits do not touch the same lines.

## Requirement map

| Requirement | Decision |
|---|---|
| A rename gives the layout entries the new key | D1 |
| A rename writes the new name into the key bindings | D1, D2, D3 |

## Reuse

- The new test: the helpers `ConfigDir`, `serving`, `rename`, `ok` and `read` that the test `the_bindings_and_the_entry_of_a_layer_get_the_new_name` uses in `crates/mu-cli/tests/world_rename.rs`.

## Invariants

- I1: A rename changes only a binding of `world-switch`, `world-connect`, `world-disconnect` or `players-refresh` whose argument is the old name. Enforced: `crates/mu-server/src/write.rs`. Test: `only_a_binding_of_the_world_gets_the_new_name` and `a_binding_that_does_not_name_the_world_is_not_changed`.

## Not covered

- A binding `draft-list <old>`. It keeps the old name, so its key names a world that does not exist. Issue #1114 tracks this.
- A binding of `output-set` that names the old world. It keeps the old name, and the user writes the new name by hand. The argument is a text with its own rules, and the server does not read them.
- The spaces and the quotes in the value of a changed binding. The rename writes the value with double quotes, and the scenarios use double quotes.
- The undo of a changed binding after a failed step. The requirement "A failed step undoes the steps before it" holds it, and this change does not edit that requirement.
