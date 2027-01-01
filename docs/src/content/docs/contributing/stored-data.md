---
title: Stored data and safety
description: Who writes the stored data of mu, what never goes into a file, and the migration of an older format.
sidebar:
  order: 9
---

This page states the rules for the data that mu keeps between two runs. These things are stored data:

- the event journal
- the configuration files
- the secret items that the server makes
- the file of the pictures
- the file of the [presence](/decisions/presence/)
- the file of the drafts of a client
- the two files of the [pairing](/decisions/pairing/): the device file of the server and the pairing file of a device

## Who writes stored data

In mu, only the server writes the configuration files, the secret items, the file of the pictures, the presence file and its device file. A client and a verb ask the server through the API, and the server writes. A person can still edit a configuration file by hand. The decision [Configuration ownership](/decisions/configuration-ownership/) gives the reason.

Two files are the exceptions, because they belong to the device and not to the server:

- The pairing file. `mu join` and `mu leave` write it on the machine of the device. Each client also writes the current addresses of its server into it.
- The file of the drafts. Each client writes the unsent text of its editors into it. The server never reads it.

No password goes into a file. A file of mu holds only a secret reference, the short text that names the place of a secret. The guide [Secrets and passwords](/guides/secrets/) lists the forms of a reference.

## Names in a public repository

The repository is public. Examples, test fixtures and documentation use made-up names for players, characters, games, hosts and accounts. Use a host under `example.org` or `example.com`. Never use the name of a real player or a real game account, and never use a real token, even an expired one.

## Migrations

From the first release, version 0.1.0, a new build of mu opens the stored data of each older build. So a change to the format of stored data ships a migration. The migration uses an existing open-source migration library, and not code of our own. A downgrade is not supported: an older build does not have to open the data of a newer one.

The design of such a change names these four things:

1. The migration: the old format, the new format, and what happens to each value that the new format cannot hold.
2. The library that runs the migration.
3. The copy of the journal that the server makes before it changes the journal, and where the copy goes.
4. A test that opens the data of an older build with the new build.

A plan review checks the design for the four items. The design rule in `openspec/config.yaml` points to this page.

### A backup is an export

A backup of `mu journal backup` is a file that the player keeps, and mu does not open it by itself. So a backup is not stored data, and a change to its format ships no migration. One duty stays: `mu journal restore` reads each kind of backup that a release wrote. These kinds are each version of the lines, as plain text and encrypted. The header of a backup holds the version of the lines. The encryption wraps the lines and does not change that version.

### The pictures are a cache

The file `images.db` keeps the pictures that the server got from the hosts. Each picture can come from its host again, so the server makes no copy of the file. It replaces a damaged file and a file of a later format with a new one.

The format of the file still moves with a migration. The crate `rusqlite_migration` runs the list in `crates/mu-server/src/images/store.rs`. To change the schema, add one migration to the end of that list.

### How a migration runs

The journal file is the first kind of stored data with a migration. The server runs it at the open of the file.

The crate `rusqlite_migration` runs the schema migrations of the journal. The file `crates/mu-core/src/journal/migrate.rs` holds one list of migrations, and that list is the only source of the schema. The format of a journal file is the count of the migrations that it holds, which SQLite keeps as `user_version`. To change the schema, add one migration to the end of the list. Never change a migration that a release shipped.

A migration never changes the journal file in its place. The server checks the hash chain of the old file first. Then it writes the new journal to `<file>.new`, and checks the new chain. It compares the events of the two files, because a good chain does not prove that the new file holds each event. A migration that loses an event, or changes a field that it must keep, fails here and leaves the old file as it was. If a migration removes or changes events on purpose, change the comparison in `crates/mu-core/src/journal/file.rs` with it. The server then keeps a copy of the old file as `<file>.format-<n>`, where `<n>` is the old format. Last, it renames `<file>.new` to the file. The decision [Journal storage](/decisions/journal-storage/) lists each step.

Two functions of the module `mu_core::journal::migrate` are the whole interface:

- `state` reads the header of a journal file with no lock and no write. Its answer is one of five states: missing, current, older, later or not a journal.
- `run` moves an older file to the current format. Its caller holds the lock of the file.

`mu doctor` reports the state of the journal file with `state`. `mu migrate --apply` and `mu doctor --fix` take the lock of the file and call `run`, so a player can move a journal with no start of the server. The guide [Check and migrate](/guides/doctor/) describes both verbs.

### The device file and the pairing file

The device file is `<journal>.devices`, beside the journal. It holds the ML-DSA-65 key and the iroh key of the server, its last UDP port, the devices and their surfaces. The host and each paired device have one row there, with the [id](/decisions/ids-and-names/#the-id-of-a-device) and the name. Each surface has one row in the table `surfaces`, with its [id](/decisions/ids-and-names/#the-id-of-a-surface), its name and the id of its device. No other file holds the name of a device or of a surface. The pairing file is `mu/pairing.db` in the data directory of a device. It holds the key of the device and the servers that it joined.

Both are SQLite files. The crate `rusqlite_migration` runs the list of each file, and `user_version` holds the format:

| File | Format | The list |
|---|---|---|
| `<journal>.devices` | 3 | `crates/mu-server/src/devices/store.rs` |
| `mu/pairing.db` | 1 | `crates/mu-remote/src/store.rs` |

The format 1 of the device file had no id and no row for the host. The migration to the format 2 gives each paired device a new id. Each device keeps its key, its name, its scope and the day of its pairing, and the server keeps its keys, so no device pairs again. The host gets its row later, at the first use of a client on it.

The format 2 had no surfaces. The migration to the format 3 adds the empty table `surfaces` and changes nothing else. So each device keeps its id, its name, its key and its scope, and the server keeps its keys. A surface gets its row at the first start of a client with its name. The file holds no word about whether a client runs a surface, because the server knows that only from the open connection.

To change the schema, add one migration to the end of the list. A test opens a file of each older format, which a build of that format wrote, so a new build that cannot read it fails. The old device files are `devices-format-1.db` and `devices-format-2.db` in `crates/mu-server/tests/data/`.

Both files hold private keys, so they have stricter rules than the other files. The module `private_file` of `mu-identity` opens them. It makes a new file with the mode 0600. It refuses a symbolic link, a file of another user and a file that the group or others can read.

The module `private_file` also makes the copy that the third item of the list above asks for. Before it runs a migration on a file of the older format `<n>`, it writes a copy of the file to `<file>.format-<n>`, with the mode 0600. So a new migration of one of these files needs no code for its copy. The rules of the copy are:

- SQLite writes the copy with `VACUUM INTO`, so the copy is whole also while another process has the file open. The copy goes to `<file>.format-<n>.part` first, and a rename then puts it in its place.
- One open at a time copies and moves a file. It holds the lock of SQLite from before the copy to the end of the migration, and each other open waits for it, also one of another process. After the wait, the other open reads the format again, so the migration runs one time.
- `mu` never replaces what is at the path of the copy. If something is there, the copy goes to the first free path of `<file>.format-<n>.2`, `<file>.format-<n>.3` and so on.
- If a copy of the format `<n>` with the same data exists, it stays, and `mu` makes no second one. A copy counts only if it is a private file, as the file itself is.
- If the copy cannot be written, the migration does not run. The file keeps its format and its bytes, and the open fails with an error that names the copy.
- A file of the format of this build gets no copy, and a new file gets none.

A copy has no time limit, but it holds data about devices. So a revoke of a device also deletes the copies of the device file and of the presence file. Nothing else deletes a copy. A remove of a surface leaves the copies, because no older format holds a surface. A start of the server that finds the record of a device that is no longer paired removes the record and leaves the copies. A revoke deletes all copies before it removes the device from the device file. If it stops before that removal, the device is still paired, and the person runs the revoke again.

The function `delete_copies` of `private_file` does this. It deletes the part file of a stopped copy, and each regular file with the name of a copy and the `application_id` of the file. Each other thing stays. If a copy cannot be deleted, the device goes in any case. A revoke then fails with an error that names each copy of the device file that stays, and the log names it too. For the presence file, the server logs one warning and tries again at its next write. If the server cannot use the presence file, it leaves the copies too, because one of them can be the only good file, and the log says so. If you add a private file that a person can remove something from, call `delete_copies` at that removal. The [file of the drafts](#the-file-of-the-drafts) is the one exception.

The journal makes its copy with the same name, `<journal>.format-<n>`, but it keeps other rules for a copy that exists. The two share the form of the name and the step of the rename, in `crates/mu-config/src/format_copy.rs`.

`mu` never replaces a file that it cannot read, because the keys in it cannot come back. The server then logs one warning that names the device file, takes no device and leaves the bytes as they are. It still serves its worlds and its Unix socket.

### The presence file

The presence file is `<journal>.presence`, beside the journal. It holds the presence record of each device and of each surface, the read positions, and the id of the journal that the positions belong to. It is a SQLite file in format 4. The crate `rusqlite_migration` runs the list in `crates/mu-server/src/presence/store.rs`, and `user_version` holds the format.

The file names a device by its [id](/decisions/ids-and-names/#the-id-of-a-device), as text of 26 characters, and it holds no name of a device. The table `surfaces` names a surface by the id of its device and its own [id](/decisions/ids-and-names/#the-id-of-a-surface), and it holds no name of a surface. It also names a world by its [id](/decisions/ids-and-names/#the-id-of-a-world), and it holds no name of a world. The column `current_world_id` of the table `records` holds the current world of a device, the column of the same name in the table `surfaces` holds the one of a surface, and the column `world_id` of the table `positions` holds the world of a position. So a rename of a device, of a surface or of a world changes no row.

The format 1 held the name of a world in these two places. The migration to the format 2 asks the journal for the id of each name. A current world or a position whose name the journal does not hold goes, because no id exists for it. Each record stays, with its time of the last use. The server writes one line into its log, with the count of the read positions of the person that went. Before the migration, `private_file` keeps a copy by the rules above, usually as `<journal>.presence.format-1`.

The format 2 named a device by the hash of its key or by a name that the client sent. The migration to the format 3 keeps each read position of the person, so no mark comes back. It drops the record of each device, with its time of the last use, its current world and its own read positions. Each device gets a new record when a client of it reports. The migration needs no value from the device file, so the two files move without each other.

The format 3 had no surfaces. The migration to the format 4 adds the empty table `surfaces`. Each record of a device stays, with its time of the last use, its current world and its read positions, and so does each read position of the person. A surface gets its record when a client first runs it.

To change the schema again, add one migration to the end of the list in `open_with`, and raise the constant `FORMAT`. A migration that needs a value of the run, such as the names of the journal, is `M::up_with_hook`, and its hook runs in the transaction of the migration. The copy needs no code. The tests start from `presence-format-1.db`, `presence-format-2.db` and `presence-format-3.db` in `crates/mu-server/tests/data/`, which builds of these formats wrote. Before you change the format, add a file of the format 4 beside them.

The module `private_file` opens this file too, with the same rules for its mode and its owner. The file holds no key, but it shows when and where a person plays.

The server never replaces a presence file that it cannot read, because a read position does not come back. It logs one warning that names the file, leaves the bytes as they are, and keeps the presence of this run in memory.

If the journal has another id than the file, the server drops the positions and keeps the records. It also drops each position after the last event of the journal, for the case of an older copy of the journal. A current world or a position with an id that the journal does not hold goes too, and the record of the device or of the surface stays.

### The file of the drafts

The file of the drafts is `mu/drafts.db` in the data directory of a device, beside the pairing file. It holds the unsent text of each editor of the clients on that device. The crate `mu-drafts` owns the file, and `mu-model` calls it on a thread of its own. A client reaches the file only through the core.

It is a SQLite file in format 2. The format 1 had no target of a draft, and the migration keeps each row with no target. The crate `rusqlite_migration` runs the list in `crates/mu-drafts/src/lib.rs`, and `user_version` holds the format. To change the schema, add one migration to the end of that list. The module `private_file` opens the file and makes the copy before a migration, with the same rules as for the pairing file. The test `crates/mu-drafts/tests/store.rs` opens `crates/mu-drafts/tests/data/drafts-format-1.db`, a file of the format 1. When you add the next format, add a file of the format before it beside that file.

A row is one draft, with an id of its own. It has the id of its world, the name of its editor and its text. It also has the time of its last change and its holder. A draft of a [bound editor](/guides/layouts/#an-editor-for-the-pages) also has its target, which is the persons of the conversation. The file names a world by its [id](/decisions/ids-and-names/#the-id-of-a-world), so a rename of a world changes no row.

The holder is the running client that has the draft. Each client makes the file `mu/drafts.locks/<id>` at its start and keeps a lock on it. The system frees the lock when the process ends, also after a kill. A draft with no holder, or with a holder whose lock is free, is free for the next client. Each start of a client deletes the lock files of the clients that ended. These lock files hold no data, so they have no format.

Three steps change the holder of a draft. A client takes the newest free draft of an editor when that editor shows for the first time. A person pulls a draft into an editor, and the draft gets that editor, its world and this client. A client saves a new draft, which it then holds. A pull and a delete are one transaction each. The transaction reads the holder of the draft before it changes the row, so two clients never get one draft. The transaction of a pull also frees the draft that the target editor held. The client saves the text of that editor before the pull, and it does not pull if that save fails. No running client changes a draft that another running client holds.

A draft goes when the person sends or clears its text. The client does not call `delete_copies` then, because the first text that a person sends would delete the only copy, which also holds the drafts of the other clients. So the copy `drafts.db.format-1` of the migration to the format 2 stays, and no step of `mu` deletes it. It is the only way back if the migration goes wrong. Only its owner can read it, but it keeps the unsent texts of the day of the migration. A person who does not want that can delete the copy by hand.

A client never replaces a file that it cannot read, because the text in it does not come back. It shows one warning that names the file, leaves the bytes as they are, and works with no saved drafts.

### The configuration files

The configuration files are TOML files that the player writes. So they are the one exception to the rule of the library. No migration library keeps the comments and the layout of a TOML file. A configuration file moves through a named step instead, and the step edits the file with the crate `toml_edit`, which keeps each comment and the order of the keys. The files of SQLite keep `rusqlite_migration`.

The list `STEPS` in `crates/mu-server/src/migrate.rs` holds each step, in the order in which they run. To move a file to a new form, add one `Step` to the end of the list. A step gives:

1. Its name, in lower case letters, digits and `-`. The name names the copy `<file>.before-<name>` of each file that the step changes, so a step that a release shipped keeps its name.
2. The kind of file that it reads: a world file, `server.toml`, a client layer or a layout file. A step never reads a file of another kind.
3. `find`, which says whether a file has the old form. It reads the content, and not the name of the file.
4. `apply`, which moves the old form to the new one. It gives the same text for the same input, because the restore depends on it.
5. `sample`, the text of a file in the old form.

The new text must pass the check of a load of its kind of file in the same build. The run makes this check before it writes. Each step gets a test of its own in `crates/mu-server/tests/config_migration.rs` that migrates an old file and shows that the new file loads. A test of the built binary runs `mu migrate --apply` on such a file too.

The settings of a device and of a surface are client layers, so each step for a client layer reads them too. Their paths hold the ids: `clients/devices/<device id>.toml` and `clients/surfaces/<device id>/<surface id>.toml`. The directory `clients/surfaces/` needed no step, because no older build wrote a file there. The server makes it at the first write of the settings of a surface.

The server never runs a step by itself. A file in an old form that no longer loads gets a notice that names the step and `mu migrate --apply`. The player runs that verb, or `mu doctor --fix`. The decision [Configuration ownership](/decisions/configuration-ownership/) states who writes a migrated file, the copies, the undo of a failed run and the restore.
