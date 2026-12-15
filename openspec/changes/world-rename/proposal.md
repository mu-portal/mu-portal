# Proposal

## Why

`mu world` has no command that gives a world a new id. A player who wants a new id moves the files by hand. The world then loses its stored password and its stored history. Issue #569 tracks this change, and it closes no other issue.

The id of a world is also in the event journal, under a hash chain. So a rename needs a journal that names a world by a key that never changes. That is a new format of stored data, and it ships with a migration.

## What Changes

- A new verb, `mu world rename <old> <new>`, and a new API call, `RenameWorld`.
- The server moves the character file and the scripts of the character.
- The server moves the secret item that it made for the world.
- The server gives the entry of the world in each `[world-layouts]` table its new key.
- The server gives the history of the world in the journal its new id.
- `<new>` is any valid world id. If its game part has no game file, the new game gets a copy of the old game file. It also gets a copy of the directory `scripts/games/<old game>/`.
- The journal file gets the format 2. A new table `worlds` maps a world key, a ULID, to the current id of the world.
- Each event stores the key, and the hash chain covers the key. A rename then changes one row of `worlds` and no event.
- **BREAKING** At the open of a journal file of the format 1, a build with this change moves the file to the format 2. An older build does not open the new file.
- **BREAKING** Each hash of the chain changes, and the genesis text becomes `mu-journal-v2`. The journal id, the sequence numbers, the event ids and the origins stay.
- The migration runs through the crate `rusqlite_migration`. It checks the old chain first, and it writes the new file beside the old one. Then it checks the new chain and keeps a copy of the old file as `<file>.format-1`. Last, it puts the new file in place.
- A backup gets the version 2, with the world key of each event. `mu journal restore` reads the versions 1 and 2.
- A restore of a version 1 backup checks the old chain and then computes the new one.

### What is not in the change

- `mu doctor` and the migration verbs of #256. The design states how they call the migration of this change.
- A rename of a connected world, of a game with all its characters, or of a type.
- A record of a rename as an event in the journal.
- A resume of a rename that a crash of the server stopped. The design states what each crash leaves and how to repair it by hand.
- The removal of the copy `<file>.format-1`. The player deletes it.
- A read of the history again by a terminal client that is attached during the rename.
- An import of events from another journal by world key.

### Choices that the owner will notice

- The command prints `<old>: renamed to <new>` and exits with status 0. A new game file prints its path on a line before it, as an add does.
- A refused rename changes nothing and exits with status 1. The list below gives each refusal.
- The old game file and the scripts of the old game stay. They also stay after the last character of that game left. `mu world remove` keeps a game file in the same way.
- The server stores a new secret item and deletes the old one. So a 1Password item that the server made gets a new item id. A hand edit of the old item is not copied.
- The new item goes to the store that `[secrets].store` names now. So an old Keychain item moves to 1Password on a server that now uses 1Password.
- A secret reference that the server did not make stays as it is. Examples are an `env:` reference and an item of the player.
- An entry of `[world-layouts]` with the key of a game is not rewritten.
- A layer file can already hold an entry with the key `<new>`. The entry of `<old>` in that file replaces it. If the file has no entry of `<old>`, the rename deletes it.
- A world that the player removes and adds again under the same id still reads its old history. Only a rename frees an id from its history.
- An attached terminal client shows `<new>` with empty panes and hides `<old>`. A client that starts after the rename shows the history under `<new>`.
- The server migrates the journal at its start, with no question. It writes one line to stderr that names the file, the two formats and the copy.
- If a copy `<file>.format-1` exists and differs from the file that the migration reads, the server does not start. It never replaces a copy.
- A journal that a version 1 backup restores has the hashes of the format 2, not the hashes of the backup.
- `rusqlite` 0.43 bundles SQLite 3.54.1. That release compiles a cached statement again on each use, which costs time on a read of the journal. SQLite 3.55.0 in `rusqlite` 0.44 fixed it.
- Not tested: the real Keychain and the real 1Password service.
- Not tested: a power loss in the middle of a rename.
- Not tested: the time of the migration of a large journal.

The rename refuses each of these cases:

- `<old>` is not a configured world, or it is a fake world.
- `<old>` is not disconnected. The error says to disconnect it first.
- `<new>` equals `<old>`, or a world `<new>` exists.
- A file or a directory is at a path of `<new>`.
- The journal holds events under the id `<new>`, from an earlier world.
- The game of `<new>` has a game file, and the renamed world gets another host, port or TLS value from it.
- The character file or the scripts directory of the character is a symbolic link.
- A file or a directory that the rename copies is a symbolic link.
- The server waits for a restore, or it has no configuration directory.
- The server cannot read the stored password of an item that it must move.
- The secret is a 1Password reference, and the server cannot learn whether it made the item.

### Differences from the convention of the field

- A migration of a database usually changes the file in place, in one transaction. This migration writes a new file and swaps it in. It keeps the old file as a copy.
- A hash chain usually never changes. This migration computes each hash again, one time, because the chain now covers a key in place of a name.
- A rename in most tools works on a running thing. This rename refuses a world that is not disconnected.
- A rename in a file system follows or moves a symbolic link. This rename refuses one.
- The files, the secret store and the journal are three stores, and a rename over them is not one transaction. If a step fails, the server undoes the finished steps.

## Capabilities

### New Capabilities

- `world-rename`: the verb `mu world rename` and the call `RenameWorld`. It holds the checks, the steps, the refusals and what a failed step leaves.
- `journal-migration`: the move of a journal file of an older format to the current format, at the open of the file. It holds the check, the copy and the swap.

### Modified Capabilities

- `event-journal`: each event of the file carries a world key, and the hash covers the key. The genesis text is `mu-journal-v2`. The journal gives the history of a world a new id. The check of a restart accepts an older format.
- `journal-backup`: a backup has the version 2, with the world key of each event. The schema file of the version 2 exists. A restore reads the versions 1 and 2.
- `telemetry`: the server makes a span for a migration of the journal.
- `config-store`: the requirement for the writes that apply a world names `RenameWorld` beside `AddWorld` and `RemoveWorld`.

## Impact

- Code in `mu-core`: the journal trait, the file journal, the memory journal and the contract tests of the journal.
- Code in `mu-server`: the store, the service and the backup.
- Code in `mu-proto`: the call `RenameWorld`, the field `world_key` and the version of a backup header.
- Code in `mu-cli`: the verb, the backup format and the schema file of the version 2.
- Dependencies: the new crate `rusqlite_migration` in `mu-core`. `rusqlite` goes back from 0.44 to 0.43, because `rusqlite_migration` 2.9.0 needs `rusqlite` 0.43. A Renovate rule holds it there. The allowlist of the boundary test changes.
- Stored data: the journal file and the backup file. The configuration files and the secret items keep their format.
- Guides: the configuration guide, the guide for the journal backup and the guide for the secrets.
- Decision pages: the journal storage, the telemetry and the configuration ownership.
- Architecture: the page for the server and the clients, and the labels of four relations in the model.
- Contributing pages: the page for stored data.
