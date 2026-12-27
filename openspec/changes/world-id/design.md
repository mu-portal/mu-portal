# Design

## Context

See `proposal.md` for the reason. `explore.md` holds the facts with their sources, and the choices C1 to C20.

The state of the code that shapes the approach:

- The journal file of the format 4 has the table `worlds`, with one row for each world that has an event: a key of 16 bytes and the current name. `FileJournal::append` makes the key at the first event. A throwaway test showed that the journal opens with a row that has no event, and that the next event of that world stores the key of the row (assumption A1 of `explore.md`).
- The trait `Journal` takes a world by its name and gives no key. `Head.worlds` gives the names by their keys, but only a journal file has a head.
- The presence file of the format 1 holds the name of a world in `records.current_world` and in `positions.world`. `Presence::rename` moves both at a rename.
- `private_file::Kind` holds its migrations as `&'static [M<'static>]`, and `private_file` makes no copy of a file.
- The server opens the presence file before `Portal::start`, because a session can record an event at its start.
- `Host::serve` builds the Lua state of each configured world and of each fake world before it picks the journal. Later, the store builds the Lua state of an added world before the portal lists the world.
- `Served::swap` loads the scripts of a world again only if a script changed.

## Goals / Non-Goals

**Goals:**

- One source for the id of a world, which each part of the server asks.
- A presence file that a rename does not touch.
- A migration of the presence file that loses no record, and that #906 can use again for the device file.

**Non-Goals:**

- A request by id, and a client that keeps its state by the id. Issue #924 holds them.
- A change of the columns `kind` and `key` of the presence file. #906 changes them.
- A new format of the journal or of a backup.

## Decisions

### D1: The journal is the one source of the id

The trait `Journal` gets two methods:

- `world_id(&self, world: &WorldName) -> Result<Ulid, JournalError>` gives the id of the name. If the journal holds no id for the name, it makes one with `Ulid::generate` and stores it before it returns.
- `worlds(&self) -> Result<BTreeMap<Ulid, WorldName>, JournalError>` gives each name by its id.

`FileJournal` writes one row into `worlds` and adds the name to the map that it keeps in memory. The row has the form that `append` writes today, so the file stays the format 4, and no hash changes. `append` finds the row and makes no second key. `MemoryJournal` keeps a map from the name to the id. Its `rename_world` moves the entry.

Each implementation of `Journal` in a test gets the two methods. The contract tests in `crates/mu-core/src/journal/contract.rs` run for the journal in memory and for the journal file, and they get the cases of `world_id`: the same name gives the same id, two names give two ids, the first event stores the id, and a rename keeps it.

Alternatives. A file of its own for the ids is a second store that the journal file must agree with after a restore and after a copy of the journal. An id in the configuration file breaks the rule of one id for one world: if a person copies a character file, two worlds have one id.

### D2: The words

The Rust code says `world_id` where it says `world_key`: `StoredEvent.world_id`, the helpers and the comments of `crates/mu-core/src/journal/file.rs` and `crates/mu-server/src/backup.rs`. The SQL columns `worlds.key` and `events.world_key` and the key `world_key` of a backup line keep their names, because those names are stored data.

### D3: One registry keeps the id of each listed world

`mu-core` gets the type `WorldIds`, in `crates/mu-core/src/world_ids.rs` (new). It holds the journal and one cell for each world. A cell is an `Arc` that holds the id, and the registry can put another id into it.

- `WorldIds::cell(&WorldName) -> Result<Arc<IdCell>, JournalError>` gives the cell of the name. For a new name it asks `Journal::world_id` first.
- `WorldIds::get(&WorldName) -> Option<Ulid>` reads a cell, with no call of the journal. The handlers of the API and the spans read the id there, so no handler takes the lock of the journal for an id.
- `WorldIds::held(&WorldName) -> Option<Ulid>` gives the id also for a world that left the list, because the journal keeps the id of each name that it knows. A name with a cell asks the journal nothing. A name with no cell reads `Journal::worlds` one time, and the registry keeps that read until a world leaves the list or a restore ends. Only the store reads the id there, for the `WorldChange` of an add, a remove, a rename and a reload. It reads the id while it holds its lock, and it gives the id back with its result: the field `id` of `WorldAdded`, `WorldRemoved` and `WorldRenamed`, and the map `ids` of `Reloaded`. The handler of the API sends that id and asks for none. So a rename that runs after the call of the store cannot change the id that the answer holds.
- `WorldIds::refresh` asks `Journal::world_id` for each cell again and gives the names whose id changed (D6).
- An event does not ask the registry. The journal puts the id of the world into each event that it gives, in the field `world_id` of `mu_core::Event`: an append sets it, and a read of the file takes it from the row of the event. So an event that waits in a subscription while its world gets another name goes out with the id of its world, and not with the id of a new world that took the name. An event that no journal of this format stored has no id: an event of a file of the format 1, and an event of a backup of the version 1. The field is in no hash.
- A retire of a world removes its cell. A rename retires the old name and adds the new one, and the journal gives the new name the same id (D5).

The portal holds the registry: `Portal::ids()` gives it. `Portal::start` makes one from its journal, and the new `Portal::start_with_ids` takes the one that `Host::serve` made (D4). The entry of a world, its session and its Lua state share the cell of the world.

A world is listed only with an id:

- At the start, `Host::serve` asks for the cell of each configured world and of each fake world (D4). A failure is the new error `ServeError::WorldId`, which names the world. `mu server` prints it and ends with the status 1.
- At a later load, the store asks for the cell before it loads the scripts of the world. If the journal fails, the store does not add the world to the portal. It reports no change of the world and one failure that names the journal, and it takes the world out of its applied set. So the next reload finds the world as new and tries again.
- `Portal::add` and `Portal::start` ask for the cell too, for a caller that did not. `Portal::add` gives `PortalError::Journal` before it lists the world. `Portal::start` cannot fail, so it writes one error into the log for a world with no id and does not list it.

Alternative. The portal can ask the journal at each use. Then each event that the API sends takes the lock that an append holds for a write to the disk.

### D4: The order of the start

`Host::serve` picks the journal first. Then it makes the `WorldIds` and asks for the cell of each configured world and of each fake world. Only then it loads the scripts of each world, with the cell of the world (D13). `serve` then runs `Presence::open` and, after it, `Portal::start_with_ids`.

So the migration of D8 finds the id of each loaded world, also of a world with no event. The existing rule stays: the presence checks the positions against the last event before a session records one.

### D5: A rename in the journal

If an event has the new name, `FileJournal::rename_world` and `MemoryJournal::rename_world` refuse the rename, as today. If the new name has a row and no event, the journal deletes that row and then gives the name to the row of the old name, in one transaction. A rename to the name of a loaded world fails before the journal, as today.

After a rename, the registry asks `world_id` for the new name and gets the id of the renamed row.

### D6: The ids after a restore

A restore replaces the table `worlds` with the worlds of the backup. After `backup::restore`, the handler `restore_journal` runs these steps before it releases the portal:

1. `Portal::refresh_ids` calls `WorldIds::refresh`. For each world whose id changed, it tells the session of the world. The session then records the gauge `mu.world.state` again: 0 for its state under the old id, and 1 under the new id (D14). Then the portal counts one change of the list, so each stream of `WatchConfig` tells its client to read the list again. It counts the change also when no id changed and when no world is loaded: the backup can hold other worlds than the journal before.
2. `Presence::follow` reads `Journal::worlds` and drops each value with an id that the journal does not hold (D9).

No script loads again. The Lua state of a world reads its id from the cell of the world (D13), so a script reads the new id from its next line on. This also holds for a fake world and for a world with a script that did not load. The notes of the first load stay as they are, and no note is recorded two times.

Alternatives. A second load of the scripts after a restore needs a way around `Served::swap`, which skips a world with the same scripts, and it records each note of a load again. A metatable on `mu.world` reads the id at each access, but the table then holds no key `id` for a loop over its keys, and the spec says that it holds exactly six keys.

### D7: `private_file` takes a list that is not static, and makes the copy

`Kind` becomes `Kind<'m>` with `migrations: &'m [M<'m>]`. `Migrations::from_slice` of `rusqlite_migration` 2.9.0 takes `&'m [M<'m>]`, so a caller can build its list at the open. The three constant kinds keep their static lists.

`connect` makes the copy. After the checks of the header and after `quick_check`, and before `to_latest`, it reads the format of the file. If the format is not 0 and is less than the count of the migrations, it writes the copy to `<path>.format-<n>`:

1. It looks at the path of the copy with `look`. A copy that is a private file of the same kind with the format `<n>` stays, and the open goes on. Another thing at the path is the new error `PrivateFileError::Copy`, which names the copy.
2. For a missing copy, it removes a file `<copy>.part` that a stopped run left. It makes `<copy>.part` with `create_new` and the mode 0600, and runs `VACUUM INTO` with that path as a bound parameter. SQLite writes a whole, consistent copy, also while another process holds the file.
3. It syncs `<copy>.part` and renames it to the copy. So the path of the copy never holds a part of a file.
4. A failure of a step is `PrivateFileError::Copy`. The migration does not run, and the file keeps its bytes.

The name `.format-<n>` and the steps part, sync and rename are the ones of the copy of the journal in `crates/mu-core/src/journal/migrate.rs`. `mu-core` and `mu-identity` both use `mu-config`. So the function of the name and the function that syncs a part and renames it move into `crates/mu-config/src/format_copy.rs` (new), and both callers use them. The journal copies bytes, and `private_file` runs `VACUUM INTO`. That one step stays in each caller.

The device file and the pairing file are at the format 1, so no copy is made for them today. #906 gets the copy of the device file with no new code.

Alternative. `std::fs::copy` under a lock is shorter, but it copies a file in the middle of a write of another process.

### D8: The format 2 of the presence file

The list of `crates/mu-server/src/presence/store.rs` gets a second migration, `M::up_with_hook`. Its SQL adds the column `records.current_world_id` and makes the table `positions_2` with the column `world_id` in the place of `world`. Its hook runs in the same transaction. For each name of the map it writes the id as text of 26 characters into `current_world_id`, and it copies the positions of the name into `positions_2`. Then it drops the column `current_world` and the table `positions`, and renames `positions_2` to `positions`. A value whose name is not in the map gets no id, so it goes, and its record stays (C2).

The format 2 has these tables:

| Table | Columns |
|---|---|
| `journal` | `id`, `journal_id` |
| `records` | `kind`, `key`, `last_used_ms`, `current_world_id` |
| `positions` | `kind`, `key`, `world_id`, `stream`, `seq`, with the primary key `kind`, `key`, `world_id`, `stream` |

The hook needs the names of the journal, so `PresenceFile::open` and `PresenceFile::open_or_create` take the map of `Journal::worlds` and build the `Kind` with it. A new file runs both migrations on empty tables. If `Presence::open` fails, the run has no `Saver`, so no later write opens the file with another map.

The four items of the page `contributing/stored-data`:

1. The migration: the format 1 to the format 2, as above. A current world or a position whose name the journal does not hold goes. Each record stays.
2. The library: `rusqlite_migration`.
3. The copy: `<journal>.presence.format-1`, which `private_file` makes before the migration (D7).
4. The test with old data: the tests of task group 4 open `crates/mu-server/tests/data/presence-format-1.db`, which a build of the format 1 wrote, and add rows to a copy of it with the column names of the format 1.

`load` reads each column by its name. The move writes one line into the log at the level info, with the path, the two formats, and the count of the values that went.

What #906 changes next: the columns `kind` and `key` of `records` and of `positions`, which name a device by the hash of its key or by its name. This change does not read them in the migration and does not rename them.

### D9: The presence keeps a world by its id in memory too

`Positions` and the current world of a record hold a `Ulid`. The edge translates:

- A report names a world by its name. `Known` gets `id_of: &dyn Fn(&WorldName) -> Option<Ulid>`, which reads `WorldIds::get`. A report for a world that is not listed is ignored, as today.
- An answer needs the name. The conversion of a snapshot reads `Journal::worlds` one time for each message and writes the name and the id. So a removed world that the journal holds still shows its name. For an id that the journal does not hold, the conversion writes no current world and no position. A rename can drop the id of a removed world with no event (D5), so this case exists between two starts.
- `Presence::rename` moves nothing. It only tells each reader of `WatchPresence`, so an attached client reads the new name at once.
- `load` and `follow` drop each current world and each position whose id is not in `Journal::worlds`, and mark the rows for the next write. `follow` also clears the current world that each attached client holds, if the journal does not hold its id. So the id does not come back into the record after one of two clients of a device leaves.

### D10: The fields of the API

| Message | Field | Number |
|---|---|---|
| `World` | `id` | 8 |
| `WorldChange` | `world_id` | 5 |
| `Event` | `world_id` | 13 |
| `Device` | `current_world_id` | 10 |
| `PresenceRecord` | `current_world_id` | 6 |
| `ReadPosition` | `world_id` | 4 |
| `StoredEvent` | `world_id`, before `world_key` | 13, as before |

No other message changes. The field `live_worlds` of `StopServerResponse` and of `RestartServerResponse` keeps its names only: it is the text of a refusal, and no client keeps state by it.

Each new field is a `string` with the 26 characters, and it is empty for no world. `StoredEvent.world_id` keeps its 16 bytes. The functions of `crates/mu-server/src/convert.rs` take the id as an argument, and their callers read it with `WorldIds::get`. Two messages can name a world that left the list: the `WorldChange` of a removal and an `Event` that the journal keeps. The store reads the id of the first one with `WorldIds::held` while it holds its lock, and the handler takes it from the result of the store (D3). The function of an `Event` takes no id as an argument: it sends the id that the event holds (D3). A test of `crates/mu-proto/src/lib.rs` holds the number of the renamed field, as the test `the_renamed_fields_keep_their_numbers` does for the fields of the change before.

### D11: The client model interface

`WorldInfo` of `crates/mu-model/src/edge.rs` gets `id: Option<String>`. `World` of the client core keeps the text of the last list, and `world_info` of `crates/mu-model/src/state.rs` copies it. An empty field of the server is `None`. The core reads the id nowhere else. The terminal client does not show it. The later Mac app reads the same field.

### D12: `mu world list --json`

`WorldCommand::List` gets the flag `--json` and the address flags that each verb with a server has. With the flag, the verb calls `ListWorlds` through `crates/mu-cli/src/remote.rs`, sorts by the name, and prints one pretty JSON array with `serde_json`, as `mu layout block-list --json` does in `crates/mu-cli/src/layout_verb.rs`. The value of `state` is the word of `mu_core::WorldState::name`: `connecting`, `connected`, `reconnecting` or `disconnected`. `crates/mu-server/src/convert.rs` gets the inverse of its function `state`, which turns the state of the API into a `WorldState`, and the verb uses it. So `mu-cli` holds no list of words of its own. An error of the call goes to stderr through `crate::fail`, with the status 1.

The call `ListWorlds` has its span on both sides, so the verb adds no span and no metric.

### D13: Lua

`load_scripts` of `crates/mu-server/src/store.rs` takes the cell of the world, and gives it to the function of `crates/mu-core/src/lua.rs` that builds the Lua state. That function sets `mu.world.id` from the cell. Before each call into a script, the hook compares the id of the cell with the one that it wrote last, and writes the key again if they differ. The key stays a plain value of the table, so the table holds exactly six keys. A script can freeze `mu.world` with `table.freeze`. The hook then makes the table writable for the one write and freezes it again. If a write fails, the hook keeps the id that it wrote last, so the next call writes again.

Each caller has the cell before it loads a script: `Host::serve` for the configured worlds and the fake worlds (D4), and the store for a later load (D3). The verbs `mu world input` and `mu world match` have no journal. They give a cell with `Ulid::nil()`, whose text is 26 zeros.

### D14: The telemetry

Each place that writes the field `mu.world` writes `mu.world.name`. Each such place of the server also writes `mu.world.id` from `WorldIds::get`, or from the cell of the session (D3). `mark_world` of `crates/mu-server/src/service.rs` writes the id only for a listed world. The handler `add_world` marks its span a second time after the add, because a new world has its id only then. `crates/mu-client/src/telemetry.rs` writes `mu.world.name` and no id. The session records the gauge `mu.world.state` with the id of its cell, and it keeps the id that it recorded last. When the portal tells it that the id changed (D6), it records 0 for its state under the old id and 1 under the new id. The names follow the OpenTelemetry form `<object>.<property>`, as `host.name` and `host.id` do.

The change adds no entry point, no exit point and no seam. `Journal::world_id` is a method of a seam that exists. It runs inside the span of the load or of the call that asks it, and a failure is counted where its caller fails. So it gets no span and no metric of its own.

### D15: The pages and the change note

Each page of the list in `proposal.md` changes in the task group of its code. One change note of the kind "Changed" names the two breaking keys, `mu.world.id` and `mu.world`, and the new flag. No page names an issue or a commit.

The architecture model stays as it is, because the target architecture has no planned part for the id of a world.

## Risks / Trade-offs

- [The migration loses a record] → The copy comes first, the SQL and the hook run in one transaction, and the tests of task group 4 compare each record and each position.
- [The presence opens before the ids exist] → D4, with the test `a_current_world_with_no_event`.
- [A script keeps the id from before a restore] → The Lua state reads the cell of the world at each call (D13), with the tests `the_key_id_follows_the_cell` and `the_id_of_the_world_after_a_restore`.
- [`VACUUM INTO` into a file that exists and is empty] → The SQLite documentation states the rule. Task 4.1 reads it before the code depends on it. If the rule differs, the copy goes to a temporary name in the same directory and is renamed with no replace.
- [A script or a dashboard of the person reads an old key] → The owner accepted both on 2026-12-27. The change note says them.
- [The count of the series of a metric] → `mu.world.id` has one value for each value of `mu.world.name`, so the count stays, except after a rename, where the name changes and the id stays.
- [A server with a full disk does not start] → The error names the world. Before, the same server started and each world stopped at its first event.
- [A stop of the server in the middle of the copy] → The copy is written as `<copy>.part` and renamed at the end (D7), and the next start removes a part that stayed.
- [Issue #749 changes the client core at the same time] → This change edits `edge.rs` and `state.rs` of `mu-model` and adds one requirement to the spec `client-model`. The change of #749 edits `commands.rs`, `tab_commands.rs`, `texts.rs` and three other requirements. Task 1.1 takes the new `main` and reads the open pull requests before the work starts.

## Migration Plan

The server moves the presence file at its first start with the new build, and makes the copy first. No verb and no step of the person is needed. To go back to the old build, the person stops the server and puts `<journal>.presence.format-1` in the place of `<journal>.presence`. A downgrade is not supported, so no code does this.

The journal needs no migration. The first start writes one row into `worlds` for each loaded world with no event.

## Requirement map

| Requirement | Decision |
|---|---|
| A world has an id from the system | D1, D3, D5 |
| The API gives the id of a world beside its name | D2, D3, D9, D10 |
| A message keeps the id of a world that left the list | D3, D10 |
| mu world list prints the id on request | D12 |
| mu world list with no flag prints no id | D12 |
| Each world of the journal has an id | D1, D2 |
| Each event of the file is chained by a hash | D2 |
| A journal in memory gives ids | D1 |
| The server lists a world only with an id | D3, D4 |
| A restore gives each world the id of the backup | D6 |
| The presence file names a world by its id | D8, D9 |
| The server moves a presence file of the format 1 | D4, D8 |
| The server copies a presence file before it moves it | D7 |
| A value with an id that the journal does not hold goes | D5, D6, D9 |
| A renamed world keeps its positions | D9 |
| A rename refuses a name that the journal knows | D5 |
| The key id of mu.world holds the id of the world | D3, D6, D13 |
| A script knows its world and the origin of a line | D13 |
| The telemetry of the server names a world by its id too | D3, D6, D14 |
| A span for each API call | D14 |
| A span for each command of a world | D14 |
| A span for each connection of a world | D14 |
| Metrics of the journal | D14 |
| Metrics of the worlds | D14 |
| The gauge of the world state | D14 |
| Metrics of a failing journal | D14 |
| A span and a metric for each fetch of a picture | D14 |
| The span of a search carries its counts | D14 |
| The metric of the dropped prompts | D14 |
| A call that the server refuses for its scope leaves a span and a warning | D14 |
| The telemetry holds no presence | D14 |
| The client library makes a span for each call | D14 |
| A snapshot gives the id of each world | D11 |

## Reuse

- The id: the crate `ulid` through `mu_core::Ulid`, as `crates/mu-core/src/journal/file.rs` makes the key of a world today.
- The two new methods of `Journal`: the trait in `crates/mu-core/src/journal.rs`, with its contract tests in `crates/mu-core/src/journal/contract.rs`.
- The migration with a hook: `M::up_with_hook` of `rusqlite_migration`, as `crates/mu-core/src/journal/migrate.rs` uses it.
- The open of a private file: `crates/mu-identity/src/private_file.rs`.
- The copy before a migration: the name `.format-<n>` and the steps part, sync and rename of `crates/mu-core/src/journal/migrate.rs`. Both callers share them through `crates/mu-config/src/format_copy.rs` (new).
- The registry of the ids: `crates/mu-core/src/world_ids.rs` (new). It follows the registry of the worlds in `crates/mu-core/src/portal.rs`, which shares one entry between the portal and a session.
- The list of the presence file: `crates/mu-server/src/presence/store.rs`.
- The file of the format 1 for the tests: `crates/mu-server/tests/data/presence-format-1.db`.
- The JSON output of a verb: `crates/mu-cli/src/layout_verb.rs`.
- The call of a verb to the server: `crates/mu-cli/src/remote.rs`.
- The load of the scripts: `load_scripts` of `crates/mu-server/src/store.rs`, which takes one more argument. No second load path is added.
- The word of a state: `WorldState::name` of `crates/mu-core/src/session.rs`.
- The conversion to the API, and the inverse for the state of a world: `crates/mu-server/src/convert.rs`.

The change adds two files of code, which the list above marks. Each other new function goes into the file of its type.

## Invariants

- I1: Two calls of `world_id` with one name give one id, also across a close and an open of a journal file. Enforced: `crates/mu-core/src/journal/file.rs`. Test: `the_same_name_gives_the_same_id` of `crates/mu-core/src/journal/contract.rs`.
- I2: The first event of a world stores the id that `world_id` gave. Enforced: `crates/mu-core/src/journal/file.rs`. Test: `the_first_event_stores_the_id_of_the_load` of `crates/mu-core/src/journal/contract.rs`.
- I3: A listed world has an id. Enforced: `crates/mu-core/src/portal.rs`. Test: `one_world_of_two_with_no_id` of `crates/mu-core/tests/portal.rs`.
- I4: The move of a presence file keeps each record. Enforced: `crates/mu-server/src/presence/store.rs`. Test: `a_name_that_the_journal_does_not_hold` of `crates/mu-server/tests/presence.rs`.
- I10: The path of a copy never holds a part of a file. Enforced: `crates/mu-identity/src/private_file.rs`. Test: `a_part_of_a_stopped_run_is_replaced` of `crates/mu-identity/src/private_file.rs`.
- I11: A script reads the id of the cell of its world at each call. Enforced: `crates/mu-core/src/lua.rs`. Test: `the_id_of_the_world_after_a_restore` of `crates/mu-cli/tests/journal_backup.rs`.
- I5: No migration of a private file runs before its copy exists. Enforced: `crates/mu-identity/src/private_file.rs`. Test: `a_path_that_the_server_cannot_write` of `crates/mu-server/tests/presence.rs`.
- I6: A presence file of the format 2 holds no name of a world. Enforced: `crates/mu-server/src/presence/store.rs`. Test: `the_rows_of_a_report` of `crates/mu-server/tests/presence.rs`.
- I7: A rename writes no row of the presence file. Enforced: `crates/mu-server/src/presence.rs`. Test: `the_file_at_a_rename` of `crates/mu-server/tests/presence.rs`.
- I8: Each code reads a column of the presence file by its name. Enforced: review alone. Test: none: the rule is about the form of the code, and the tests of I4 fail for a value in a wrong column.
- I9: A renamed field of the API keeps its number. Enforced: `crates/mu-proto/proto/mu/v1/portal.proto`. Test: `the_field_world_id_keeps_its_number` of `crates/mu-proto/src/lib.rs`.

## Not covered

- A journal that cannot store an id directly after a restore. The restore wrote the whole file a moment before, so the case needs a disk that fails between two writes. The cell of the world then keeps its old id until the next start, and the log holds one error.
- A presence file of the format 1 that an old build writes again after the copy exists. The copy then holds the older rows, and the server keeps it. A downgrade is not supported.
- A person who edits `<journal>.presence.format-1`. mu never reads the copy after it is made.
- The ids of `live_worlds` in the answer of a refused stop or restart. The field holds names for a text that a person reads. Issue #924 can add ids if a client needs them.
- A client that holds an id from before a restore and sends it. No request takes an id in this change. Issue #924 lists the case.
- The id in the spans of a client. A client sends the name until #924.
- The text of the error of `mu world list --json` with no server. The test reads the status and that stderr holds one line.
- Two servers on one journal file. The lock of the journal file refuses the second one before it asks for an id.
- The words of the pages and of the comments. A read checks them.
