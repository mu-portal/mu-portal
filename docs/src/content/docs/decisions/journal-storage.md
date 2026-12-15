---
title: Journal storage
description: The journal of the server is one SQLite file, with a SHA3-512 hash chain over its events.
sidebar:
  order: 27
---

## Decision

The server keeps its journal in one SQLite file. The file keeps every event with no limit. The default file is `mu/journal.db` under `XDG_DATA_HOME`, and not under `XDG_STATE_HOME`, because the journal is user data that a backup and an export read. XDG keeps the state directory for logs and history that a user can lose. A journal in memory is still there for tests and on request, with `--journal-kind memory`. `--journal-file` names the file, and only with the kind `db`. A magic file name such as `memory` takes a name away from the files, so the kind has its own flag.

The crate `rusqlite` holds the database code, with the SQLite that it bundles. So Linux and macOS run the same SQLite release, with FTS5 for a later search.

Each event of the file carries a SHA3-512 hash. The hash of one event covers the hash of the event before it, so the events form a chain. At each start, the server computes the chain again. A file that does not match stops the start.

Each journal has a journal id, a ULID. A ULID is an id of 26 characters, and ULIDs sort by the time of their creation. A journal file keeps its id across a restart. A memory journal gets a new id at each start. The first message of each stream carries the journal id, so a client can tell a new journal from the same journal. The id names the journal, not its history: a copy of a journal file keeps the id, and the two copies can then record different events.

## The file

The file is a SQLite database. Its `application_id` is `0x6d756a6c`, the bytes `mujl`, and its `user_version` is 1, the format. The server refuses a database with another application id or another format.

The table `meta` holds one row for each key:

| Key | Value |
|---|---|
| `journal_id` | The journal id, a ULID as 26 characters |
| `created_ms` | The time of the creation, in milliseconds since the Unix epoch |
| `anchor_seq` | The number before the first kept event, or 0 |
| `anchor_hash` | The hash at `anchor_seq`, 64 bytes. With `anchor_seq` 0, it is the genesis hash |
| `last_seq` | The number of the last event, or `anchor_seq` with no event |
| `last_hash` | The hash of the last event, or `anchor_hash` with no event |

The table `events` holds one row for each event:

| Column | Holds |
|---|---|
| `seq` | The sequence number |
| `id` | The ULID of the event, 16 bytes |
| `origin_journal` | The journal id of the journal that first recorded the event, 16 bytes |
| `origin_seq` | The sequence number of the event in that journal |
| `world` | The world id, as `game/character` |
| `kind` | The snake-case name of the kind of event |
| `source` | The snake-case name of the source |
| `text` | The text, with the configured login password of the world masked |
| `time_ns` | Nanoseconds since the Unix epoch |
| `depth` | The depth of the command chain that made the event |
| `streams` | The stream names, joined by one space |
| `hash` | The SHA3-512 hash of the chain, 64 bytes |

Both tables are `STRICT`, and no column can be empty. The index `events_world` on `world` and `seq` serves the read of one world.

The file stores the kind and the source by name, and not by number. So a new order of the kinds does not change the meaning of a file.

An event that the server records has its own journal id and its own number as its origin. An import keeps the origin of the source, so the hash of an imported event still names where it came from.

Each append writes the event, `last_seq` and `last_hash` in one transaction. So a deleted last row breaks the check at the next start.

## The hash chain

The genesis hash is the hash before the first event:

```text
genesis = SHA3-512("mu-journal-v1" || 0x00 || journal id)
```

The journal id here is the 16 bytes of the ULID.

The hash of event n is the hash of the hash before it and the encoding of event n:

```text
hash(n) = SHA3-512(hash(n - 1) || encode(event n))
hash(0) = genesis
```

The encoding writes these fields in this order. A number is a signed 64-bit integer in 8 bytes, big-endian, so a time before the Unix epoch is negative. A text is its length in bytes as a number, then its bytes in UTF-8.

1. `seq`, a number
2. `id`, 16 bytes
3. `origin_journal`, 16 bytes
4. `origin_seq`, a number
5. `world`, a text
6. `kind`, a text
7. `source`, a text
8. `text`, a text
9. `time_ns`, a number
10. `depth`, a number
11. the count of the stream names, a number
12. each stream name, a text

The hash covers `seq`, so a deleted, added or moved row breaks the chain. The genesis covers the journal id, so the chain of one journal does not pass the check as the chain of another.

The owner chose SHA-3 over SHA-512. Speed does not matter at the rate of play. The later signatures with ML-DSA and the later encryption with ML-KEM use the Keccak family inside. SHA-3 also resists length extension.

A fixed byte layout replaced a standard encoding. Deterministic CBOR and JSON canonicalization are standards, but a claim of either needs a test for each clause, and each adds a crate. Protobuf is not canonical.

## The open of the file

The server opens the file in these steps. Each failure stops the start with status 1, and its error names the file and the cause.

1. The server makes the directory of the file with the mode 0700. It refuses a directory above the file that another user than root owns, or that the group or others can write with no sticky bit. Such a user can put another directory in its place.
2. The server takes the lock `<file>.lock`. If another server holds it, the error says that another server uses the journal.
3. The server refuses a symbolic link at the path of the file. A link can point the journal at a file that the user did not name. It also refuses a directory or another thing that is not a plain file, and changes nothing there.
4. The server refuses a `<file>-journal` that holds data. A journal file is always in WAL mode, so a rollback journal next to it is not part of the journal, and SQLite copies its pages into the file at the open.
5. If no file exists, or the file has zero bytes, the server refuses a `<file>-wal` that holds data, for the same reason. Then it sets up the new journal in `<file>.new` with the mode 0600, writes the schema in one transaction, and renames `<file>.new` to the file. So a crash leaves no half-made journal, only a `<file>.new` that the next open makes again.
6. The server gives the file the mode 0600 before SQLite opens it, so the WAL that SQLite makes gets the same mode.
7. The server sets `locking_mode = EXCLUSIVE`, and makes sure that SQLite kept it.
8. The server reads the application id, the format and the rows of `meta`. It refuses a file that is not a journal, and a row that is missing or does not read. The error names the row.
9. The server computes the chain again from the anchor. It refuses at the first event that does not read or whose hash does not match, as `event <n>`. It also refuses a chain that does not end at `last_seq` with `last_hash`.
10. The server sets the WAL mode, and makes sure that SQLite kept it. It gives the WAL the mode 0600.

The steps 8 and 9 write nothing. When the server refuses a file, SQLite does not copy the WAL into the file at the close. So a refused file and its WAL keep their bytes, also after a crash.

The check of a restart runs before the old server stops, so it cannot take the lock. It checks the directories, and it reads the first 100 bytes of the file: the mark of SQLite, the application id and the format. It does not compute the chain. A file that goes bad after the check stops the new start.

The server sets `locking_mode = EXCLUSIVE` before the first read. So SQLite keeps the WAL index in memory and makes no `-shm` file, and no other process can write the file while the server runs.

The server writes in WAL mode with `synchronous = NORMAL`. A crash of the process loses no recorded event. A crash of the system or a power loss can lose the last events since the last checkpoint, and does not damage the file.

## What reads the file later

Later changes build these readers. Each one reads data that the file already holds.

| Reader | What it reads | Why the file is enough |
|---|---|---|
| Backup | Through the API: the header with the journal id and the anchor, then each event with its hash, as JSON Lines | A restore writes each row again and checks the chain from the anchor. The [backup guide](/guides/journal-backup/) tells how |
| Export | The events in order, the journal id and the anchor | Each row holds every field of an event and its hash. A reader computes the chain again |
| Import | An export | The ULID of each event finds a duplicate. An import gives each event a new number in the chain of the target, and keeps its origin |
| Archive by age | The events from the anchor to a number k | The archive is an export of that range. The file then sets `anchor_seq` to k and `anchor_hash` to the hash of k, and deletes the rows. The check already starts at the anchor |
| Search | `text`, by `seq` | An FTS5 table that a later change builds from `events` and can build again |
| Text and HTML logs | The events of one world | The index `events_world` |
| Signatures | The hash of the last event | An ML-DSA signature over the journal id, a number and its hash signs each event up to that number |

A later change can also prove the history to a client. Each event on the stream can carry its hash, and the first message of a stream can carry the hash before its first event. Then a client knows that a resume continues the same history, and not only the same journal id. A server identity that a client can check, and an ML-DSA signature over the hash of the last event, can use the same chain. The file already holds each hash that this needs.

## What the journal masks

The journal masks one secret: the configured login password of each world. The server masks it in the login line before the append, so the journal records the login line with no password. The journal keeps each other line as it was typed. In a game, any line can hold a secret, such as a page to another player, and no rule can find each one. So the journal does not try to find them. To keep a secret out of the journal, do not type it into a world.

## Reason

A journal that a restart loses cannot be the source of truth that the [structured journal](/decisions/structured-journal/) asks for. SQLite gives one file, transactions, an index for each world and full-text search, and the bundled release behaves the same on each system.

The hash chain lets the server and any later reader find a changed, deleted or moved event. The journal id and the origin of each event let a backup, an export and an import name what they hold.

The check of the chain reads the whole file at each start. SHA3-512 hashes hundreds of megabytes each second on a laptop, so a year of heavy play costs some seconds. A later change can store checked points.

## Alternatives

- `sqlx`: it is async and brings a runtime and a pool that the synchronous journal does not need.
- `redb` and `fjall`: they have no full-text search.
- An append log of our own: it writes again what SQLite already does.
- The SQLite of the system: the release of macOS changes with each release of the OS.
- `synchronous = FULL`: it writes each event to the disk before the append returns, and that delays every world.

## Source

The OpenSpec change `journal-on-disk` recorded it.
