# Proposal

## Why

Four follow-up issues merged code or found an old word, and left the spec text as it was. So five specs do not say what `mu` does at the places that issue #1111 lists. This change corrects those texts and closes #1111.

## What Changes

- `config-store`: `mu config show` prints the defaults of the tables `seen` and `time-dividers` if an older server does not send them (#896).
- `world-config`: under `scripts`, a link to nothing counts by its name. `mu` ignores it, unless it has the name of a Lua file. The rule that an entry that cannot be read is an error does not cover such a link (#387).
- `world-config`: the requirement "The tables and arrays of a layer" gets the name "The tables of a layer", because a layer has no array at its top level (#470).
- `journal-backup`: the text says "id" and not "key" for the id of a world. The field `world_key` keeps its name (#1021).
- `world-rename`: the error of a failed undo says when the world itself is out of the server (#1021).
- `server-process`: a world that the server already started to connect by itself comes back after a restart (#1021).

No item is **BREAKING**. The delta removes two requirements of `journal-backup` and adds each one again under a new name, with the same behavior.

## Choices that the owner notices

`mu` does the same before and after this change. The owner sees these choices in the specs only:

- The text for #896 names two tables, and not each setting. For another setting that a server does not send, the command prints an empty value or `false`.
- The text for #387 states what `mu` does today. The issue proposed an error for a link to nothing in the place of a layer directory. That error would be new behavior, and it would hold every world.
- Two requirements of `journal-backup` get a new name and move to the end of the spec. OpenSpec refuses a new scenario title in a modified requirement.

## Differences from the convention of the field

None.

## Not in this change

- A change to behavior.
- A time limit for the upload of a restore. `mu` has none, so #1021 keeps this item.
- The requirement "A rename gives the layout entries the new key" of `world-rename`, which has its own change.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `config-store`: a new requirement for the defaults of a table that the server does not send.
- `world-config`: a new requirement for a link to nothing under `scripts`, a sentence on it in the requirement of the character files, and a new name for one requirement.
- `journal-backup`: the word "id" for the id of a world in three requirements and four scenarios.
- `world-rename`: the error of an undo that cannot add the world again.
- `server-process`: the restart of a server that already started to connect a world.

## Impact

Only files under `openspec/`, and tests for the scenarios that have none. No docs page, command, verb or word changes, and no user sees a difference, so the change gets no change note.
