# Proposal

## Why

A rename of a world also writes the new name into the key bindings that name the world, since pull request #1102. The spec `world-rename` still says that each other line of a client layer file stays, so the spec and `mu` disagree. Issue #1109 tracks this change, and this change closes it. The follow-up issue #1026 asked for the behavior.

## What Changes

- The requirement about the layout entries of a client layer file gets an exception. A key binding whose entry takes a world, and whose argument is the old name, does not stay as it is.
- A new requirement says which key bindings get the new name: the bindings of `world-switch`, `world-connect`, `world-disconnect` and `players-refresh` whose argument is the old name.
- The new requirement also says which bindings stay. A binding of `output-set` keeps the old name, because its argument is a text that can hold a list of worlds.
- Three new scenarios show the two client layer files, the four entries, and the bindings that stay.

Not in this change:

- A change to the behavior of the rename.
- A rename inside the argument of `output-set`. The guide "The configuration" tells the user to write the new name by hand.
- The requirement about the undo of a failed rename.

### Choices that the owner notices

None in the use of `mu`, because `mu` does the same before and after this change. In the spec, the rule for the bindings is a requirement of its own. One requirement for the layout entries and the bindings would have more than 500 characters, and `openspec validate --specs --strict` refuses that.

This change does not differ from a convention of the field.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `world-rename`: a rename writes the new name into the key bindings that name the world.

## Impact

`openspec/specs/world-rename/spec.md`, and one new test in `crates/mu-cli/tests/world_rename.rs`, because no test runs two of the scenarios through the `mu` binary. A user of `mu` sees no change, so there is no change note. No command, verb or word changes, so no docs page changes.
