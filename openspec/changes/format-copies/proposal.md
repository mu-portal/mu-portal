# Proposal

## Why

Before mu moves a private file to a new format, it keeps a copy of the old file. No lock covers this step, so a second process can put a copy of the migrated file over the good copy. An older copy also blocks the copy of newer data, and each copy keeps the devices that a later revoke or forget removes. Issue #967 tracks this change, in Phase 2, and the change closes it. The device file gets its second format next (#906), so the rules must hold before that.

## What Changes

- One process at a time copies and migrates a private file. A second one waits, and then finds the file in the new format.
- mu never replaces a copy and never refuses a migration because of an old one. If the name `<file>.format-<n>` is in use, the copy gets the next free name: `<file>.format-<n>.2`, then `.3`.
- If a copy with the same data exists, mu writes no second one.
- `mu device revoke` deletes the copies of the device file and of the presence file. `mu device forget` deletes the copies of the presence file.

## Choices that the owner notices

- A copy stays with no limit of time or count until a revoke or a forget. Each different old state of a file adds one copy.
- A revoke or a forget deletes all copies of the file, also a copy that never held the device. A person can then not go back to an old format.
- A revoke deletes the copies of both files before it removes the device. If it stops early, the device is still paired, and the person runs the revoke again.
- The server removes the record of a device that is no longer paired at its start, as today. This deletes no copy.
- A directory or a file of another kind at the name of a copy no longer stops the migration. mu leaves it alone, takes the next free name, and never deletes it.
- If mu cannot delete a copy of the device file, the revoke still takes effect. `mu device revoke` then exits with status 1, says that the device is revoked, and names each copy that stays.
- If the server cannot delete a copy of the presence file, the record still goes. The log gets one warning that names the copy, and the server tries again at its next write. `mu device forget` does not show this, because the server writes the file after the answer.
- A revoke and a forget also delete the part file of a stopped copy.

Not tested: a power loss between the copy and the migration.

## Differences from the convention of the field

Many programs keep one backup with a fixed name and replace it at each update. mu keeps each different one, because the older copy can be the only one with the data that the person wants.

## Not in this change

- The copies of the journal. They keep their rules, and a revoke does not change the journal.
- A new format of a file. No stored data changes.
- A verb that lists, restores or deletes copies.
- `mu leave`. It deletes no copy: the pairing file has one format, and the server knows the device until a revoke.

## Documentation

The guide `guides/devices.md` and the page `contributing/stored-data.md` change. No command, verb, noun or word changes. The change gets one change note of the kind Changed and one of the kind Fixed.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `device-presence`: the copy of the presence file gets a free name and one writer, and it goes at a forget or a revoke.
- `device-pairing`: a revoke deletes the copies of the device file.

## Impact

`crates/mu-config/src/format_copy.rs`, `crates/mu-identity/src/private_file.rs`, `crates/mu-server/src/presence.rs`, `crates/mu-server/src/presence/store.rs`, `crates/mu-server/src/devices/` and their tests, two docs pages and two change notes. No change of the API, a stored format or a dependency.
