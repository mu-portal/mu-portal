---
name: world-id
mode: full
status: adopted
recall: done
---
# Exploration: world-id

## Problem

Question: How does the key that the journal holds for each world become the id of the world for the whole of mu: when a world gets it, which stored data and which messages hold it, and what happens to a record whose id the journal does not hold?

Why: The rule of #883 says that stored data holds an id and that a person reads and types a name. The journal follows it since format 2, but only the journal knows the id of a world. The presence file holds the name of a world, so each rename moves its rows. The API gives a client only the name. A world with no event has no id at all. Issue #905 tracks the work, and it is the first of the chain #905, #906, #907, #751 and #449.

If nothing is done: The presence file keeps the name, and a rename keeps moving its rows. The change of the surfaces (#751) and the world tabs of a surface (#449) cannot point to a world by an id. The pages keep two words, "world key" and "id", for one thing.

- K1: An id comes from the system and never changes. A name comes from a person. (Sean, 2026-12-26, decisions/ids-and-names.md)
- K2: The key of the journal is the id of a world. Its form, a ULID, stays. The journal gets no migration and no hash changes. (issue #905, Ask 1; choice C5 of the exploration `id-and-name`)
- K3: A world gets its id when the server first loads it from the configuration, and not at its first event. (issue #905, Ask 2)
- K4: The presence file names a world by its id. That change ships a migration through `rusqlite_migration`, with a copy of the file first and a test that opens a file of format 1. No downgrade. (issue #905, Ask 3; contributing/stored-data.md)
- K5: A presence record never expires by age or count. Only `mu device forget` or a revoke removes one. The migration keeps each record. (Sean, 2026-12-23, engram 2xweg14rp0)
- K6: The API gives the id of each world, and the client model interface holds it. The TUI and the later Mac app use that one interface. (issue #905, Ask 4; engram k8z6psssy9)
- K7: A configuration file keeps the name. At the load, the server finds the id for the name. (issue #905, Ask 5)
- K8: `mu world rename` changes the name in the journal and in each configuration file that holds it. No other stored record changes. (issue #905, Ask 6)
- K9: A person sees an id only on request: in `--json` output and in the backup file. No command takes an id. (Sean, 2026-12-26, choice C3 of the exploration `id-and-name`)
- K10: The id of a device and the id of a block are not in this change. #906 changes the presence file and the device file next, so this change makes no decision that #906 must undo.
- K11: Read a column or a field by its name, never by its number. (rule nqxggcyg05)

## Parts

- The journal: a world gets its id at the load of the configuration, and the journal gives the id for a name. The journal in memory gets ids too.
- The presence file: format 2 holds the id of a world, with a migration and a copy of the file.
- The API and the client model interface: the id of each world.
- What a person and a script see: the `--json` output, the Lua table `mu.world`, the telemetry.
- The words: the pages and the specs say "the id of a world" where they say "world key".

## Facts

<!-- F1, F2. The source is a path, a command or a link -->

| id | fact | source |
|---|---|---|
| F1 | The journal makes the key of a world at the first event of that world, in `append`. A world with no event has no row in `worlds`. | crates/mu-core/src/journal/file.rs:1347 |
| F2 | No code deletes a row of `worlds`. `mu world remove` does not touch the journal: the file of the removal names no journal. So a world that is removed and added again with the same name gets the same key and its old history. | crates/mu-server/src/store/worlds.rs:283, `rg -c journal crates/mu-server/src/store/worlds.rs` gives no line |
| F3 | The spec knows the history of a removed world: a rename to a name that the journal knows fails, and its scenario is "The history of a removed world". | openspec/specs/world-rename/spec.md:242 |
| F4 | A bad character file removes no world at a reload: the server keeps the last good world. A bad configuration stops a start. So only a removal, by the verb or by a delete of the file, takes a world out. | openspec/specs/config-store/spec.md:849, openspec/specs/world-config/spec.md:456 |
| F5 | The journal in memory holds only events, a channel and a maker of event ids. It has no key of a world, and its rename changes the name in each event. | crates/mu-core/src/journal.rs:579, crates/mu-core/src/journal.rs:724 |
| F6 | The trait `Journal` takes a world by its name in each method, and gives no key. Only `Head.worlds` and `StoredEvent.world_key` hold a key, for a backup. | crates/mu-core/src/journal.rs:456, crates/mu-core/src/journal.rs:369, crates/mu-core/src/journal.rs:385 |
| F7 | The presence file of format 1 holds the name of a world in `records.current_world` and in `positions.world`. The column `world` is a part of the primary key of `positions`. | crates/mu-server/src/presence/store.rs:18 |
| F8 | The server has a presence file only with a journal file, as `<journal>.presence`. With a journal in memory, the presence stays in memory. | crates/mu-cli/src/server.rs:444 |
| F9 | At the start, the server opens the journal first, and then the presence file with the journal at hand. The worlds of the configuration are known then. | crates/mu-server/src/serve.rs:138 |
| F10 | If the journal has another id than the presence file, the server drops each position and keeps each record with its current world. It also drops each position past the last event. | crates/mu-server/src/presence.rs:575, openspec/specs/device-presence/spec.md:183 |
| F11 | A report sets the current world of a record only to a world that the server has. The current world of a stored record is not checked at the load, so the record of a device that does not report keeps the name of a removed world. | crates/mu-server/src/presence.rs:500 |
| F12 | A rename moves the positions and each current world of the old name to the new name, in memory and then in the file. | crates/mu-server/src/presence.rs:609, crates/mu-server/src/service.rs:1761 |
| F13 | The module `private_file` opens the presence file and runs its migrations at the open. Its list is a static slice with one migration, and the module makes no copy of a file. No private file has a second format yet. | crates/mu-identity/src/private_file.rs:128, crates/mu-identity/src/private_file.rs:277 |
| F14 | A hook of `rusqlite_migration` is a closure that is `'static + Clone + Send + Sync`, and it runs in the transaction of its migration, after the SQL. So a hook can hold a map from the names to the ids. The workspace has the version 2.9.0, and the journal uses hooks already. | https://docs.rs/rusqlite_migration/latest/src/rusqlite_migration/lib.rs.html, Cargo.toml:162, crates/mu-core/src/journal/migrate.rs:112 |
| F15 | `mu migrate` and `mu doctor` do not know the presence file. Only the server moves it, at its open. | `rg -i presence crates/mu-cli/src/doctor_verb.rs crates/mu-cli/src/migrate_verb.rs crates/mu-server/src/migrate.rs` gives no line |
| F16 | A test opens a presence file of format 1 today: `a_presence_file_of_format_1_opens`. | crates/mu-server/tests/presence.rs:569 |
| F17 | The message `World` of the API holds the name and no id. Each request names a world by the field `world`, a name. `PresenceRecord.current_world`, `Device.current_world`, `ReadPosition.world` and `ReportPresenceRequest` hold names. The one id of a world in the API is `StoredEvent.world_key`, 16 bytes, field 13. | crates/mu-proto/proto/mu/v1/portal.proto:277, crates/mu-proto/proto/mu/v1/portal.proto:954, crates/mu-proto/proto/mu/v1/portal.proto:1294 |
| F18 | The client model interface holds a world as a `String` with its name, and `WorldInfo` has `name` and no id. | crates/mu-model/src/edge.rs:472, crates/mu-model/src/core.rs:106 |
| F19 | `mu world list` and `mu world show` read the configuration directory and ask no server. `mu world list` prints one name on each line. The only verbs with `--json` are two verbs of `mu layout`. | crates/mu-cli/src/world.rs:158, crates/mu-cli/src/layout_verb.rs:179 |
| F20 | The Lua table `mu.world` holds `name` and `id` with the same text, the name. The decision page says that a later version changes or removes `id`. None of the `.lua` files of the repository reads it. | crates/mu-core/src/lua.rs:865, docs/src/content/docs/decisions/ids-and-names.md:60, openspec/changes/archive/2026-12-27-name-in-code/explore.md:88 |
| F21 | The telemetry holds the name of a world in the field `mu.world` of its spans and metrics. The decision page says that this field holds the name. | docs/src/content/docs/decisions/telemetry.md:30, docs/src/content/docs/decisions/ids-and-names.md:64 |
| F22 | The secret item that the server makes for a world has the name as its key: the account of the Keychain item, and the field `world` of a 1Password item. The character file holds the reference to the item as text, and a rename makes a new item and deletes the old one. | crates/mu-server/src/secrets.rs:438, openspec/specs/world-rename/spec.md:82 |
| F23 | A backup holds the name and the key of the world in each event line, under `world` and `world_key`. Its header lists no world. A restore does not read `Head.worlds`. A world with no event is not in a backup. | crates/mu-cli/src/backup_format.rs:48, crates/mu-core/src/journal.rs:367 |
| F24 | A restore needs a journal with no event. It writes a new file from the events of the backup and puts it in the place of the journal. A backup of version 2 keeps each key, and one of version 1 gives each world a new key. | crates/mu-server/src/serve.rs:105, crates/mu-core/src/journal/file.rs:1760, openspec/specs/journal-backup/spec.md:113 |
| F25 | A rename edits the keys of `[world-layouts]` in each client layer. It does not edit a layout file. | crates/mu-server/src/store/rename.rs:820 |
| F26 | The list `worlds` of an output holds patterns. A pattern with no `*` and no `?` is a whole world name, such as `alpha/aria`. | docs/src/content/docs/guides/layouts.md:156 |
| F27 | The first save of a built-in layout for an entry of `[world-layouts]` gives the new layout the name `<device>.<game>.<character>`. The entry holds that name, so the layout still loads after a rename of the world. | crates/mu-config/src/world_name.rs:431 |
| F28 | The spec `event-journal` says that each world with an event has a world key and that the journal makes it at the first event. The spec `device-presence` has the requirement "A renamed world keeps its positions". | openspec/specs/event-journal/spec.md:572, openspec/specs/device-presence/spec.md:202 |
| F29 | The words "world key" are on the pages `decisions/journal-storage.md` and `guides/journal-backup.md`, and in the specs `event-journal` and `journal-backup`. | `rg -n "world key" docs/src/content/docs openspec/specs` |
| F30 | These requests of the API name a world that exists: `SendRequest`, `RecordTypedRequest`, `ConnectRequest`, `DisconnectRequest`, `RefreshPlayerNamesRequest`, `RemoveWorldRequest`, `RenameWorldRequest.world`, `GetSecretStoreRequest`, `SetWorldPasswordRequest`, `SearchLinesRequest`, and `ReportPresenceRequest` with its `ReadPosition`. `AddWorldRequest.world` and `RenameWorldRequest.new_world` hold a new name. `EditLayoutRequest.world` and `OutputTable.worlds` hold a key or a pattern of the configuration. The answers with a world are `Event`, `World`, `WorldChange`, `Device`, `PresenceRecord`, `ReadPosition`, `StoredEvent` and the lists `live_worlds`. | crates/mu-proto/proto/mu/v1/portal.proto:211 |
| F31 | The client core and the TUI hold a world as a `String` with its name at 107 places in 22 files of `mu-model` and `mu-tui`. The client library has 9 methods that take a world. The spike `spikes/native-log` uses the API from Rust and Swift and is outside the workspace. | `rg -n "world: (String\|&str\|Option<String>)" crates/mu-model/src crates/mu-tui/src`, crates/mu-client/src/client.rs |
| F32 | A journal file accepts a row of `worlds` with no event. The check at the open passes, the head lists the key, and the first event of that world stores the key of the row. | a throwaway test in crates/mu-core/src/journal/file.rs, run on 2026-12-27 with `cargo nextest run -p mu-core -E 'test(probe_a_world_row_with_no_event)'`, 1 passed, then removed |
| F33 | The rename in the journal refuses a new name that has a row in `worlds`. Today a row means an event. After this change, each loaded world has a row. | crates/mu-core/src/journal/file.rs:1437 |
| F34 | A server that waits for a restore needs a journal with no event, and it counts events and not rows of `worlds`. A restore puts a new file in the place of the journal and reads the table `worlds` of that file again. | crates/mu-server/src/serve.rs:105, crates/mu-core/src/journal/file.rs:1906 |
| F35 | `mu layout block-list --json` prints one JSON array of objects, with 2 spaces of indent. | crates/mu-cli/src/layout_verb.rs:544 |
| F36 | The naming rules of OpenTelemetry ask for the form `{object}.{property}`, and for the name of the property in the name: `file.owner.name` and not `file.owner`. Their examples are `host.name` and `container.id`. | https://opentelemetry.io/docs/specs/semconv/general/naming/ |
| F37 | The workspace builds `rusqlite` with the features `bundled` and `cache` only. | Cargo.toml:158 |

## Assumptions

<!-- A1, A2. The status is open, tested, accepted or broken. The memory is the id of the engram record, or none: <reason> -->

| id | assumption | if false | status | evidence | memory |
|---|---|---|---|---|---|
| A1 | The journal can hold the id of a world that has no event, as a row of the table `worlds`, with no change of the format. | The id of such a world needs another place, or the journal needs a new format. | tested | F32 | none: the code holds it |
| A2 | At the open of the presence file, the server knows the id for each name: the journal is open, and the worlds of the configuration are loaded. | The migration cannot write ids, and the file needs a second step after the open. | tested | F9, F8 | none: the code holds it |
| A3 | A hook of the migration library can hold the map from the names to the ids, and it runs in the transaction of the migration. | The migration needs code of our own beside the library. | tested | F14 | none: the documentation of the library holds it |

## Choices

<!-- C1, C2. A thing that the change leaves out is a choice too. decided is operator or agent. hard (hard to undo), notice (the operator notices it in use) and shown (the operator saw it) are yes or no -->

| id | question | answer | decided | hard | notice | shown |
|---|---|---|---|---|---|---|
| C1 | Does a world that is removed and added again with the same name keep its id and its history? | Yes, as today. The journal keeps the name and the id of a removed world. An add with that name gets the id, the history and the read positions back. `mu world remove` and a delete of the character file by hand behave the same. C16 holds the one exception, for a removed world with no event. | operator | no | yes | yes |
| C2 | What happens to a value of the presence file that names a world whose id the journal does not hold? | The value goes, and each record stays. The current world of the record is none until a client of that device reports again. A read position of such a world goes. This holds after another journal at the same path, after a restore, and in the migration of format 1 for a name that the journal does not know. The file holds only ids, and no name beside them. | operator | no | yes | yes |
| C3 | Which key does the secret item of a world have? | The name, as today: the account of the Keychain item and the field `world` of a 1Password item. A rename makes a new item and deletes the old one. | operator | no | yes | yes |
| C4 | Which calls of the API take the id of a world? | Each request that names a world that exists takes its id. A client holds ids and sends them. The operator said on 2026-12-27 that this is the only way to make ids not performative. | operator | no | yes | yes |
| C5 | Where does a person see the id of a world? | `mu world list --json` asks the running server and prints the name, the id and the state of each world. With no server it fails with the status 1. `mu world list` with no flag stays as it is and needs no server. | operator | no | yes | yes |
| C6 | What does the Lua key `mu.world.id` give? | The id of the world, as 26 upper-case characters. `mu.world.name` gives the name. The change note says that a script that compares `mu.world.id` with a name stops matching. | operator | no | yes | yes |
| C7 | Which fields does the telemetry have for a world? | The field `mu.world` becomes `mu.world.name`, and a new field `mu.world.id` holds the id. | operator | no | yes | yes |
| C8 | How does the work land? | As two changes. #905 holds the server side: the id at the load, the presence file of format 2, the id in each answer of the API and in the client model interface, `mu world list --json`, Lua and the telemetry. Issue #924 holds C4: the requests by id and the client that keeps ids. It comes after #905 and before #923 and #906. | operator | no | yes | yes |
| C9 | What does an answer of the API hold for a world? | The id, and the name beside it. A client keeps its state by the id and shows the name. | operator | no | yes | yes |
| C10 | Does this change make a rename edit the layout files? | No. Issue #923 of Phase 2 holds it. The operator put it after #924 in the plan on 2026-12-27. A rename then rewrites each pattern of `worlds` that is exactly the old name. | operator | no | yes | yes |
| C11 | Does a backup list the worlds? | Not in this change. Issue #925 holds the larger aim of the operator: a backup holds the whole state of the system, which is the configuration, the journal and each other kind of state, and a restore can take one kind, beside what a backup does today. The backup of this change stays at the version 2. | operator | no | yes | yes |
| C12 | Which form has the id of a world in the presence file of format 2? | Text of 26 upper-case characters, in the columns `records.current_world_id` and `positions.world_id`. The columns `kind` and `key` of a device stay as they are, because #906 changes them next. | agent | yes | no | yes |
| C13 | Which messages of the API get the id in #905? | Each answer that names a world gets the id as text of 26 characters, beside the name: `World`, `WorldChange`, `Event`, `Device`, `PresenceRecord` and `ReadPosition`. No request changes in #905. `StoredEvent.world_key` gets the name `world_id` with the same number and the same bytes. `WorldInfo` of the client model interface gets `id`. | agent | no | yes | yes |
| C14 | Which words change? | The pages and the specs say "the id of a world" where they say "world key", and the Rust code says `world_id`. The columns `worlds.key` and `events.world_key` of the journal and the key `world_key` of a backup line stay, because the journal format and the version 2 of a backup do not change. | agent | no | yes | yes |
| C15 | Does a journal in memory give ids? | Yes. It gives each world an id at the load and keeps the ids in memory. A restart loses them with the journal. | agent | no | no | yes |
| C16 | What does a rename do when the new name has a row in the journal? | It fails if the journal holds an event of that name, as today. If the name belongs to a removed world with no event, the rename takes the name, and the journal drops the row and the id of that removed world. A rename to the name of a loaded world fails before, as today. | agent | no | yes | yes |
| C17 | In which order does the server start? | It opens the journal, gives each loaded world an id, and then opens the presence file. So the migration of format 1 finds the id of each loaded world. | agent | no | no | yes |
| C18 | Which id has a world after a restore? | A world of the backup has the id of the backup. Each other loaded world gets an id again after the restore. No request takes an id in #905, so no client holds an id that a restore replaced. | agent | no | no | yes |
| C19 | What does `mu world list --json` print? | One JSON array, in the order of the names. Each object has `name`, `id` and `state`. | agent | no | yes | yes |
| C20 | Where does the copy of the presence file go? | To `<journal>.presence.format-1`, with the mode 0600, before the migration runs. The module `private_file` makes it, so #906 uses the same step for the device file. A copy that exists is not replaced. | agent | no | yes | yes |

## Options

<!-- Two rows or more for each choice with hard: yes. One of them does not take for granted what the others do. depends on holds assumption ids, or none -->

| choice | option | depends on | source |
|---|---|---|---|
| C12 | Text of 26 upper-case characters, the form in which mu writes an id. The same file holds the id of the journal as text already. | A1, A2 | F7, docs/src/content/docs/decisions/ids-and-names.md |
| C12 | A BLOB of 16 bytes, as the journal stores it. It is smaller, and a person who reads the file with `sqlite3` sees no id. | A1, A2 | F1, crates/mu-core/src/journal/file.rs:675 |
| C12 | Keep the name in the file and find the id at each load. It needs no id in the journal for a world with no event, but a rename still moves rows, which K4 ends. | none | F7, F12 |

## Stored names

<!-- N1, N2. Each thing whose name or key is stored, and what happens for each event. "not supported: <reason>" is an answer -->

| id | name | renamed | moved | copied | merged | made again |
|---|---|---|---|---|---|---|
| N1 | The id of a world in the journal: `worlds.key` and `events.world_key` | not supported: an id never changes. A rename of the world changes `worlds.name` only. | A backup of the version 2 and its restore keep each id. A restore of a backup of the version 1 gives each world a new id. | A copy of the journal file keeps each id, and the id of the journal too. | not supported: no verb joins two worlds, and a restore refuses an id with two names. | A world that is removed and added again with the same name gets the same id (C1). A new journal gives each world a new id. |
| N2 | The id of a world in the presence file: `records.current_world_id` and `positions.world_id` | A rename of the world changes nothing in the file. | After a restore or with another journal at the path, a value whose id the journal does not hold goes, and each record stays (C2). | A copy of the presence file beside a copy of its journal keeps each value. | not supported: no verb joins two worlds. | A world that is added again gets its id back, so its positions count again. |
| N3 | The name of a world in the configuration: the path of the character file, the directory of its scripts, the keys of `[world-layouts]`, a pattern of `worlds` and the reference to its secret item | `mu world rename` moves the file, the scripts, the layout entries and the secret item that the server made. A pattern of `worlds` stays until #923. | A rename into another game is the same verb. | not supported: no verb copies a world. A copy of a character file by hand is a new world with a new name and a new id. | not supported: a rename refuses a name that a loaded world has. | The file of a removed world that comes back under the same name is the same world (C1). |
| N4 | The id of a world that a Lua script of a person keeps, from `mu.world.id` | The id stays, so what the script keeps still fits. | After a restore of a backup of the version 1 or with a new journal, the world has another id. mu does not edit what a script keeps. | not supported: mu copies no data of a script. | not supported: no verb joins two worlds. | The same id comes back with the same name (C1). |
| N5 | The fields `mu.world.name` and `mu.world.id` in a telemetry store outside mu | The name of the series changes, and the id stays. | After a restore of a backup of the version 1 or with a new journal, the id changes and the name stays. | not supported: mu copies no telemetry. | not supported: no verb joins two worlds. | The same id comes back with the same name (C1). |

## Prior art

<!-- P1, P2. The verdict is adopt, wrap, borrow, build or not-searched. A source is an https link that was opened -->

| id | problem | verdict | queries | sources | reason |
|---|---|---|---|---|---|
| P1 | A thing that is deleted and made again under the same name: is it the same thing? | borrow | The page that the exploration `id-and-name` named for this pattern, opened again by its address | https://kubernetes.io/docs/concepts/overview/working-with-objects/names/ | Kubernetes gives each object a name from the client and a UID from the system, and a new object with an old name gets a new UID, to tell "historical occurrences of similar entities" apart. mu takes the split of name and id. It differs for the removal on purpose (C1): the journal keeps the history of a world by its id, and a person who adds a world again after a wrong removal expects the history. |
| P2 | A migration of one SQLite file that needs values from another file. | adopt | The documentation of the migration library of the workspace, asked for "M::up_with_hook signature and the MigrationHook trait" | https://docs.rs/rusqlite_migration/latest/src/rusqlite_migration/lib.rs.html | The crate `rusqlite_migration` 2.9.0 is a dependency already, under the Apache-2.0 license, and the journal uses its hooks. A hook is a closure that can hold a map, and it runs in the transaction of the migration. Nothing new is adopted. |
| P3 | The names of two telemetry fields for one object, its name and its id. | borrow | The naming page of the OpenTelemetry semantic conventions, opened by its address | https://opentelemetry.io/docs/specs/semconv/general/naming/ | The page asks for `{object}.{property}` and gives `host.name` and `container.id`. So `mu.world.name` and `mu.world.id` follow the convention, and the bare `mu.world` did not. |

## Walkthrough

1. The person installs the new build and starts the server. The server gives each loaded world an id. It copies `<journal>.presence` to `<journal>.presence.format-1` and moves the file to the format 2. Each device record is there as before.
2. `mu world list` prints `alpha/aria` and `beta/bryn`, one on each line, as before. It needs no server.
3. `mu world list --json` asks the server and prints:
   ```json
   [
     {
       "name": "alpha/aria",
       "id": "01JG3ZK0A1B2C3D4E5F6G7H8J9",
       "state": "connected"
     },
     {
       "name": "beta/bryn",
       "id": "01JG3ZK0A9Z8Y7X6W5V4T3S2R1",
       "state": "disconnected"
     }
   ]
   ```
   `beta/bryn` never connected, and it has an id.
4. With no server, `mu world list --json` prints one error line on stderr, which says that the id of a world comes from the server, and the exit status is 1.
5. The person disconnects `alpha/aria` and runs `mu world rename alpha/aria alpha/cara`. `mu world list --json` shows `alpha/cara` with the id `01JG3ZK0A1B2C3D4E5F6G7H8J9`. The presence file did not change, and the lines that the person saw still count as seen.
6. The person runs `mu world remove alpha/cara` and later adds `alpha/cara` again. It has the same id and its history.
7. A Lua script reads `mu.world.id` and gets `01JG3ZK0A1B2C3D4E5F6G7H8J9`. It reads `mu.world.name` and gets `alpha/cara`.
8. A span of a connection reads `world.connection{mu.world.name=alpha/cara mu.world.id=01JG3ZK0A1B2C3D4E5F6G7H8J9}`. No span has the field `mu.world`.
9. `mu device list` shows the current world of each device by its name, as before. After a restore into a new journal, a device whose current world had no event shows none until its client reports again.
10. A line of a backup still holds `"world":"alpha/cara"` and `world_key` with the same id.

## Risks

<!-- R1, R2. The outcome is tested, designed-out or accepted -->

| id | risk | outcome | evidence |
|---|---|---|---|
| R1 | The migration of the presence file loses a record or a position that the journal still fits. | designed-out | K4, C20, A3: the copy comes first, the SQL and the hook run in one transaction, and a test opens a file of format 1 and compares each record and each position. |
| R2 | The server opens the presence file before the loaded worlds have ids, so the migration finds no id for the current world of a world with no event. | designed-out | C17, with a test of a format 1 file whose current world has no event. |
| R3 | A script of a person compares `mu.world.id` with a name and stops matching with no error. | accepted | C6: the operator chose the id on 2026-12-27. The change note says it. |
| R4 | A dashboard or a query of the person reads the field `mu.world`, which goes. | accepted | C7: the operator chose `mu.world.name` and `mu.world.id` on 2026-12-27. The change note says it. |
| R5 | #906 must change the presence file again and undo a part of this change. | designed-out | C12 and K10: this change touches only the two columns of a world. The design names the columns that #906 changes. |
| R6 | A restore replaces an id that the server gave at the load, and a client still holds the old one. | designed-out | C18: no request takes an id in #905. Issue #924 lists the case as an open point. |
| R7 | After this change each loaded world has a row in the journal, so a rename to a name that was used once and has no history fails for ever. | designed-out | F33, C16, with a test. |

## Attack

<!-- The session attacks its own record. looked at names the rows and files that you read for the check. found is none, or ids of ## Objections -->

| check | looked at | found |
|---|---|---|
| premise | C1, C2, C12, C16, C17, C18, the rows of Options, N1 to N5, F1, F2, F10, F11, F33, F34 | O1, O2 |
| old-data | F7, F10, F11, F13, F23, F24, K4, K5, N1, N2. A file of format 1 with a position under a name that the journal does not know, with a current world of a removed world, and with the id of another journal. A journal of today with the rows of removed worlds. A backup of the versions 1 and 2. A script and a dashboard of the person, R3 and R4. | none |
| evidence | A1 against the run of the throwaway test, A2 against crates/mu-server/src/serve.rs:138 and crates/mu-cli/src/server.rs:444, A3 against the source of the library. C1 to C11 against the eleven answers of the operator in the three rounds of 2026-12-27. | none |
| cells | C1, C2, C4, C6, C7, C12, C13, C14, C16, C19, C20 | none |
| undecided | The ten steps of the walkthrough, the five parts, R1 to R7, crates/mu-server/src/devices/api.rs:101 | none |
| unasked | C5, C7, C16, C19, C20 against the text of issue #905 and the answers of the operator | none |
| prior-art | P1 against the opened page of Kubernetes, P2 against the opened source of the library and Cargo.toml:162, P3 against the opened page of OpenTelemetry | none |
| contradiction | C1 against C16, K3 against C18, K9 against C4, C4 against C8 and C13, C2 against K5 | O1 |

## Objections

<!-- O1, O2. What the attack found. A point that a builder can settle alone is no objection. against is a row id. The answer is fixed, refuted or accepted. shown is yes or no -->

| id | against | claim | answer | evidence | shown |
|---|---|---|---|---|---|
| O1 | C1 | C1 says that a removed world keeps its id. K3 gives each loaded world a row in the journal, and the rename refuses a name with a row. So a name that a person used once for a world with no event blocks each later rename to it, and a builder who follows C1 alone keeps that row for ever. | fixed | C16 states the exception, and C1 names it. F33 shows the check. The operator saw C16 in the list of the choices of the agent on 2026-12-27. | yes |
| O2 | C12 | The migration writes an id for each name. If the server opens the presence file before the loaded worlds have ids, the current world of a device in a world with no event is lost, though the world exists. | fixed | C17 gives the order of the start, and R2 names the test. | yes |

## Not yet specified

- What the list of the devices shows for a current world that is removed and that the journal still knows. A builder can settle it: the journal gives the name.
- The text of the error of `mu world list --json` with no server, and the words of `state`.
- The open points of #924: the numbers of the new request fields, how a verb finds the id for a name that a person typed, a client that holds an id that a restore replaced, and the id in the spans of a client.
- The open points of #923 and of #925. Each issue lists them.
- Issue #749 blocks #905 since 2026-12-27. Its change `tab-step-after-first-list` edits the client core and the spec `client-model`. The change of this record is not made before that change merges.
