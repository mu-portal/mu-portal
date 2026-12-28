# Proposal

## Why

The rule of the change `id-and-name` says that stored data holds an id, and that a person reads and types a name. The journal follows the rule since its format 2: it holds a key for each world, and a rename changes one name. But only the journal knows that key. A world with no event has none, the presence file holds the name of a world, and the API gives a client only the name. So each rename still moves rows of the presence file, and no later change can point to a world by an id.

Issue #905 tracks the work. It is the third of the five changes of issue #883, and the first of the chain #905, #924, #923, #906, #907, #751 and #449.

## What Changes

- The key that the journal holds for a world is the id of the world. Its form, a ULID, stays. The journal file keeps its format, and no hash changes.
- When the server loads a world from the configuration, the world gets its id. It no longer waits for its first event. A journal in memory gives ids too, and loses them at a restart.
- The presence file moves to the format 2, which names a world by its id. The move is a migration through `rusqlite_migration`. The server first copies the file to `<journal>.presence.format-1`. Each presence record stays.
- A value of the presence file that names an id that the journal does not hold goes, and its record stays. This holds in the migration, after a restore and with another journal at the same path.
- Seven messages of the API that name a world give the id beside the name: `World`, `WorldChange`, `Event`, `Device`, `PresenceRecord`, `ReadPosition` and `StoredEvent`. No request changes.
- `WorldInfo` of the client model interface gets the field `id`.
- `mu world list` gets the flag `--json`. With it, the verb asks the running server and prints the name, the id and the state of each world.
- **BREAKING**: the Lua key `mu.world.id` gives the id of the world. Before, it gave the name. `mu.world.name` gives the name.
- **BREAKING**: the telemetry field `mu.world` becomes `mu.world.name`, and a new field `mu.world.id` holds the id.
- A rename to a name that belongs to a removed world with no event takes the name. The id of that removed world goes.
- The pages, the specs and the Rust code say "the id of a world" where they say "world key".

## Not in this change

- A request of the API that takes the id of a world, and a client that keeps its state by the id. Issue #924 holds both, and it comes next.
- An edit of a layout file at a rename. Issue #923 holds it.
- A backup that lists the worlds or holds more than the journal. Issue #925 holds it. The lines of a backup stay at the version 2, with the key `world_key`.
- The id of a device and of a block. #906 and #907 hold them. This change does not touch the columns `kind` and `key` of the presence file, which name a device.
- A change of the journal format. The columns `worlds.key` and `events.world_key` keep their names.
- The secret item of a world. Its key stays the name, and a rename moves the item as before.
- A command that takes an id. A person types a name.
- The ids of `live_worlds` in the answer of a refused stop or restart. The field holds names for a text that a person reads.
- The titles of the scenarios that say "world key" or "old key". OpenSpec cannot rename a scenario in a delta.
- The spec `journal-backup`. It names the key `world_key` of a backup line, which stays.

## Choices that the owner notices

- `mu world list --json` needs a running server, because only the server knows the id. With no server it prints one error on stderr and exits with the status 1. `mu world list` with no flag stays as it is and needs no server.
- The JSON is one array in the order of the names. Each object has the keys `name`, `id` and `state`.
- An id shows as 26 upper-case characters, such as `01JG3ZK0A1B2C3D4E5F6G7H8J9`.
- A world that is removed and added again with the same name gets its old id, its history and its read positions back. `mu world remove` and a delete of the character file by hand behave the same.
- After a restore of a backup, a world of the backup has the id of the backup. A loaded world that the backup does not hold gets a new id.
- After a restore, or with another journal at the same path, `mu device list` can show no current world for a device. The value comes back with the next report of a client of that device.
- A new file `<journal>.presence.format-1` stands beside the journal after the first start of the new build. It has the mode 0600. mu never reads it again, and the person can delete it.
- A script that compares `mu.world.id` with a name stops matching, with no error.
- `mu world input` and `mu world match` run a script with no server, so they know no id. There, `mu.world.id` holds `00000000000000000000000000`.
- If the journal cannot store the id of a world at the start, the server does not start, and its error names the world. Before, such a server started, and each world stopped at its first event. If the journal fails at a later add, the server does not list the world.
- If `<journal>.presence.format-1` is a thing that is not a presence file of the format 1, the server does not move the presence file. It logs one warning and keeps the presence of the run in memory.
- After a restore, each client reads the list of the worlds again, and each script reads the new id from its next line on. No script loads again.
- A dashboard or a query that reads the field `mu.world` gets nothing. The fields are `mu.world.name` and `mu.world.id`.
- A span of a client has `mu.world.name` and no `mu.world.id`, because a client sends the name until #924.
- A client of an older build works with a server of the new build, and the other way too. Each new field of the API has a new number, and no old field changes.
- An older build does not open a presence file of the format 2. It keeps the presence in memory and leaves the file as it is.
- Untested items: the words of the pages and of the comments. A search and a read check them, and no test does.

## Where the change differs from the convention of the field

- A system such as Kubernetes gives a new id to a thing that is deleted and made again under the same name. mu gives the old id back, because the journal keeps the history of a world by its id, and a person who adds a world again after a wrong removal expects that history.
- A project often keeps an old telemetry field for one release beside the new one. mu switches at once, because `mu.world` and `mu.world.name` hold the same text, and each span and each metric then holds it twice.
- A migration of a database file often runs in a verb of its own. The presence file moves at the open by the server, as each private file of mu does, because only the server opens it.

## Documentation pages

This change adds no client command, no verb and no concept that a player meets, and it adds no word to the dictionary of the commands in `crates/mu-tui/src/dictionary.rs`. It adds one flag to one verb. It changes these pages:

- Decision page: `docs/src/content/docs/decisions/ids-and-names.md`. It states the id of a world as built, and the Lua key.
- Glossary: `docs/src/content/docs/glossary.md`, the entries "id" and "world".
- Decision page: `docs/src/content/docs/decisions/journal-storage.md`, which says "world key".
- Decision page: `docs/src/content/docs/decisions/presence.md`, for the id in the presence file.
- Decision page: `docs/src/content/docs/decisions/telemetry.md`, the table of the fields.
- Contributing page: `docs/src/content/docs/contributing/stored-data.md`, the parts "The presence file" and "The device file and the pairing file", for the format 2 and the copy.
- Guide: `docs/src/content/docs/guides/configuration.md`, the row `mu.world` of the Lua table and the part of `mu world list`.
- Guide: `docs/src/content/docs/guides/telemetry.md`, each field `mu.world`.
- Guide: `docs/src/content/docs/guides/journal-backup.md`, which says "world keys".
- Guide: `docs/src/content/docs/guides/devices.md`, for the current world after a restore.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `ids-and-names`: new requirements for the id of a world, for the id in seven messages of the API, and for `mu world list --json`.
- `event-journal`: the requirement "Each world of the file has a world key" gets the name "Each world of the journal has an id", and a world gets its id at its load. The requirement "Each event of the file is chained by a hash" says "the id of the world" where it said "world key", with no change of a hash. New requirements cover the journal in memory, a journal that cannot store an id, and the ids after a restore.
- `device-presence`: new requirements for the format 2 of the presence file, for its migration and for its copy. A new requirement states the rule for an id that the journal does not hold. The requirement "A renamed world keeps its positions" says that a rename changes no row of the file.
- `world-rename`: the requirement "A rename refuses a name that the journal knows" gets the case of a removed world with no event.
- `lua-scripts`: the requirement "A script knows its world and the origin of a line" states that `id` holds the id. A new requirement states the form of the id, the id after a restore, and the id with no server.
- `telemetry`: each requirement that names the field `mu.world` names `mu.world.name`. A new requirement states the field `mu.world.id`, and the gauge of the state after a restore.
- `client-connection`: the requirement for the span of a client names `mu.world.name`.
- `client-model`: a new requirement states the field `id` of a world in the snapshot.

## Impact

- Code: `mu-core` (the trait `Journal`, the journal file, the journal in memory, the new registry of the ids, the session, Lua), `mu-server` (the start, the store, the presence, the handlers, the conversion to the API, the telemetry fields), `mu-identity` (`private_file`, for the copy and for a list of migrations with a hook), `mu-config` (the shared steps of a copy), `mu-proto`, `mu-model` (`edge.rs`, `state.rs`), `mu-client` (the field of its spans), `mu-cli` (`world.rs`), and `mu-fake-server`.
- API: `crates/mu-proto/proto/mu/v1/portal.proto`. Six messages get a new field with a new number. `StoredEvent.world_key` gets the name `world_id`, with the same number and the same type.
- Architecture model: none. The target architecture has no planned part for the id of a world.
- Client model interface: `crates/mu-model/src/edge.rs`. The terminal client and the later Mac app read it.
- Stored data: the presence file, format 1 to format 2. The journal file gets a row in `worlds` for each loaded world with no event, in the same format.
- Output: `mu world list --json`.
- Lua: `crates/mu-core/src/lua.rs`.
- Telemetry: each span and each metric with a world.
- Dependencies: none. The workspace has `ulid` and `rusqlite_migration`.
- Other work: issue #749 blocks #905, and its pull request #927 is open. It changes `commands.rs`, `tab_commands.rs` and `texts.rs` of `mu-model` and three requirements of the spec `client-model`. This change edits none of them. #906 changes the presence file and the device file after this change.
