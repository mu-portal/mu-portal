# Proposal

## Why

An output of a layout can name a world in its list `worlds`, such as `worlds = ["alpha/aria"]`. `mu world rename` does not change that list. After the rename, the output shows no line of the renamed world, and nothing says why. Issue #923 tracks this change, in Phase 2, and the change closes it.

## What Changes

- A rename of a world writes the new name into each list `worlds` that holds exactly the old name, in each layout file. A pattern with `*` or `?` stays.
- The edit changes only the pattern. Each comment and each other line of the file stays, and the file keeps its name.
- The step has an undo, as each other step of a rename has.
- A layout file that does not load refuses the rename before the first write.
- The rename prints one line on stderr for each output that no longer shows the world.
- The rename adds a step to the list of the saves of each layout that it changes, so that a client still follows a block that a save renamed before.
- The rename does not write over a client layer or a layout file that somebody changed after the check of the rename.

## Choices that the owner notices

- The line on stderr is `mu world: warning: clients/layouts/game.toml: outputs.pages.worlds: alpha/aria matched "alpha/*", and gamma/gil matches no pattern, so this output no longer shows the world`. The line does not change the exit status or stdout.
- The rename prints no such line if another pattern of the list matches the new name, and none for a table whose output no line of the layout places.
- The rename prints nothing about an output that starts to show the world, such as one with `gamma/*`.
- Each file under `clients/layouts/` that does not load refuses each rename, also a file that no client uses. The error names the file and the reason. For a file in an old form, it also names the step of the migration. A directory of the client files that the server cannot read, such as `clients/layouts`, refuses each rename too.
- A pattern with upper-case letters, such as `Alpha/Aria`, names the world too, so the rename changes it. The new name is in lower case.
- A list that holds the old name and the new name holds the new name two times after the rename. The file loads, and the output shows each line one time.
- In a running client, the pane of a changed list starts empty. Its lines come back when the client starts again. The guide says so, and #1025 makes the pane keep its lines.
- A client that edits a layout at the moment of the rename ends that edit with no save, as with each other change of the file.
- A key binding with the name of the world, such as `world-switch alpha/aria`, keeps the old name. The guide says so already, and #1026 changes it.

Not tested: a layout file with the line ends of Windows. The edit writes the line ends of Unix, as the edit of a client layer does today.

## Differences from the convention of the field

None. A tool that renames a thing changes each reference to it, and it leaves a glob of the person alone.

## Not in this change

- The id of a world.
- A pattern with `*` or `?` that no longer matches the renamed world. It stays, and the rename only says so.
- The name of a layout file, such as `<device>.<game>.<character>`.
- The pane of a changed list in a running client (#1025), and the key bindings (#1026).
- A rename of a device.

## Documentation

The guides `guides/configuration.md` and `guides/layouts.md` and the decision page `decisions/configuration-ownership.md` change. No command, verb, noun or word changes. The change gets one change note of the kind Changed.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `world-rename`: a rename changes the lists `worlds` of the layout files, refuses a layout file that does not load, and says which output no longer shows the world.
- `config-store`: a rename of a world adds a step to the steps of each layout that it changes.

## Impact

- `crates/mu-server`: the rename of a world, and one new edit of the text of a layout file.
- `crates/mu-proto`: `RenameWorldResponse` gets the field `unmatched`. An older client ignores it.
- `crates/mu-cli`: `mu world rename` prints the new lines.
- No format of stored data changes.
