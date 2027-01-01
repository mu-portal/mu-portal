---
title: Journal storage
description: The journal of the server is one SQLite file, with a SHA3-512 hash chain over its events.
sidebar:
  order: 27
---

## Decision

The server keeps its journal in one SQLite file. The file keeps every event with no limit. The default file is `mu/journal.db` under `XDG_DATA_HOME`, and not under `XDG_STATE_HOME`, because the journal is user data that a backup and an export read. XDG keeps the state directory for logs and history that a user can lose. A journal in memory is still there for tests and on request, with `--journal-kind memory`. `--journal-file` names the file, and only with the kind `db`. A magic file name such as `memory` takes a name away from the files, so the kind has its own flag.

The crate `rusqlite` holds the database code, with the SQLite that it bundles. So Linux and macOS run the same SQLite release, with FTS5 for the index of the search.

Each event of the file carries a SHA3-512 hash. The hash of one event covers the hash of the event before it, so the events form a chain. At each start, the server computes the chain again. A file that does not match stops the start.

Each journal has a journal id, a ULID. A ULID is an id of 26 characters, and ULIDs sort by the time of their creation. A journal file keeps its id across a restart. The journal gets a new id only if a move to a newer format, or a restore, removes an event. A memory journal gets a new id at each start. The first message of each stream carries the journal id, so a client can tell a new journal from the same journal. The id names the journal, not its history: a copy of a journal file keeps the id, and the two copies can then record different events.

## The file

The file is a SQLite database. Its `application_id` is `0x6d756a6c`, the bytes `mujl`, and its `user_version` is 5, the format. The server refuses a database with another application id or a later format. It moves a file of an older format to the format 5 before it serves, as [The move of an older format](#the-move-of-an-older-format) tells.

The format is the count of the schema migrations that the file holds. The crate `rusqlite_migration` runs the migrations and keeps that count in `user_version`. A new file runs each migration on an empty database, so a new file and a moved file have the same schema.

The table `meta` holds one row for each key:

| Key | Value |
|---|---|
| `journal_id` | The journal id, a ULID as 26 characters |
| `created_ms` | The time of the creation, in milliseconds since the Unix epoch |
| `anchor_seq` | The number before the first kept event, or 0 |
| `anchor_hash` | The hash at `anchor_seq`, 64 bytes. With `anchor_seq` 0, it is the genesis hash |
| `last_seq` | The number of the last event, or `anchor_seq` with no event |
| `last_hash` | The hash of the last event, or `anchor_hash` with no event |
| `streams_version` | The version of the streams, a ULID as 26 characters. It is new after each change of the streams |

The table `worlds` holds one row for each world that has an id:

| Column | Holds |
|---|---|
| `key` | The id of the world, a ULID of 16 bytes. The journal makes it when the server loads the world |
| `name` | The current name of the world, as `game/character`. No two rows have the same name |

The table `events` holds one row for each event:

| Column | Holds |
|---|---|
| `seq` | The sequence number |
| `id` | The ULID of the event, 16 bytes |
| `origin_journal` | The journal id of the journal that first recorded the event, 16 bytes |
| `origin_seq` | The sequence number of the event in that journal |
| `world_key` | The id of the world of the event, 16 bytes |
| `kind` | The snake-case name of the kind of event |
| `source` | The snake-case name of the source |
| `text` | The text, with the configured login password of the world masked |
| `time_ns` | Nanoseconds since the Unix epoch |
| `depth` | The depth of the command chain that made the event |
| `metadata` | The [metadata](#the-metadata-of-an-event) as a JSON object of strings, or NULL with no metadata |
| `hash` | The SHA3-512 hash of the chain, 64 bytes |

The three tables are `STRICT`, and only the column `metadata` can be NULL. The index `events_world` on `world_key` and `seq` serves the read of one world.

The journal holds the [id of each world](/decisions/ids-and-names/). A world gets its id when the server loads it for the first time, so a world with no event has a row in `worlds` too. The two columns keep the names `key` and `world_key`, because a column name is stored data.

An event stores the id of the world, and not the world name. So a rename of a world changes one row of `worlds`, and no event and no hash. The id of a world never changes. A new world can later take the old name. It then gets a new id, so the new world does not get the old history. A rename can also take a name that has a row and no event. The journal then removes that row first. Each read joins `worlds`, so an event always shows the current name of its world.

The file stores the kind and the source by name, and not by number. So a new order of the kinds does not change the meaning of a file.

An event that the server records has its own journal id and its own number as its origin. An import keeps the origin of the source, so the hash of an imported event still names where it came from.

Each append writes the event, `last_seq`, `last_hash` and the entry of the index in one transaction. So a deleted last row breaks the check at the next start.

### The metadata of an event

The metadata of an event holds what mu knows about the event and cannot find out again from its text. It has zero or more keys, each with a text as its value. A key has 1 to 64 characters in parts with a `.` between them, and a part has lower-case letters, digits, `-` and `_`. The keys and the values of one event have at most 4096 bytes of UTF-8 together. The journal refuses an event that breaks a rule, and it never cuts a value.

A key that starts with `mu.` belongs to mu. Today mu writes two keys. `mu.reply` with the value `player_names` marks a line that answers the command with which mu asks for the [list of players](/decisions/internal-streams/). The player did not send that command, and the text of the line does not show it. So nothing else in the file says it. `mu.typed_to` is on a `typed` event of an editor that is bound to an output of pages. Its value is a JSON array of the names of the persons that the text was for, and an empty array for the tab `all`. The text of the event is what the editor held, so it does not name them.

A later build can write a key that an older build of the same format does not know. The older build keeps that key, and the key changes nothing else. The hash of the event covers it, and a backup holds it.

### The streams of a line

An event does not store its streams, because they are a result and not a fact. The server can find them again from the text of the line and the line rules. So an event of the file never goes out of date after a change of the rules.

Two tables beside the events keep the result, so that a read does not match each pattern again:

| Table | Column | Holds |
|---|---|---|
| `line_streams` | `seq` | The sequence number of a line |
| `line_streams` | `streams` | The names of its streams, joined by one space |
| `stream_rules` | `world_key` | The id of a world, 16 bytes |
| `stream_rules` | `rules` | The fingerprint of the rules that gave the streams of its lines |

A line with no row in `line_streams` is in the stream `main`. The metadata alone gives the stream of a line that answers a command of mu, so such a line has no row.

The hash chain does not cover the two tables, and a backup does not hold them. The server can build them again from the events and the rules.

### What a change of the line rules costs

If a change of the line rules or of `match_kib` can change the streams of a line, the server judges each line of the world again. The session of the world waits for the end. In that time it reads nothing from the game, and `mu config reload` gives no answer.

The example `ic_search_cost` of `mu-core` measures such a change on a journal file with 1 million lines of 80 characters. These numbers come from a release build on a laptop with an Apple M4 Max. Each one is the longest of three changes.

| Rules | Time to judge the lines | Time to write the streams |
|---|---|---|
| 3 | 1.3 seconds | 0.6 seconds |
| 63 | 5.6 seconds | 0.5 seconds |

Only the last rule matched, so each line went through every rule. Each line got another stream than `main`, so `line_streams` held 1 million rows. They made the file 9 megabytes larger, from 335 to 344 megabytes.

A pattern can be much slower than these. A rule with one match above 250 milliseconds is off for the rest of the older lines.

## The index of the lines

A search for a text in the lines of a journal reads the table `line_index`. It is an FTS5 table, and the format 3 added it. FTS5 is the full-text search of SQLite.

The index has one entry for each line. A line is a line of the game or a line that the player sent. Each other event has no entry. The row id of an entry is the sequence number of its event, so an entry points back to its event.

An entry holds the text of the line as the screen shows it, with no color code, in lowercase. FTS5 cuts that text into windows of 3 characters, and it keeps a list of the lines that hold each window. It keeps the case of each character as the server gives it, and it changes no accent.

The table stores no text. The table `events` holds the text of each line already, and a second copy makes the file larger for no use. The entry also differs from the text of the event, because it has no color code and no uppercase letter. So a search gives the event itself, with its codes, and the index only finds it.

Three paths write an event into a journal file: a record, the restore of a backup, and the move of an older format. Each one writes the entry in the transaction of the event. The hash chain does not cover the index, because the index holds nothing that the events do not hold. The move of an older format can build it again from the events.

### What the index decides

The index does not decide which line matches. It only chooses the rows that the server reads.

For each word of the search text that has 3 characters or more, the server takes the windows of 3 characters of the word in lowercase. It asks the index for the lines that hold each window, at most 32 windows in one statement. A line that matches holds each window. But a line that holds each window does not always match, because the index does not know the case of a letter, the order of the words or the end of a word. So the server reads each line that the index gives, and the [match rule](/guides/client/#what-matches) decides it. Fewer windows give more lines to read, and never fewer matches.

A word of 1 or 2 characters has no window. If no word of the search text has a window, the server does not use the index. It reads the rows of `events` in order and decides each line with the match rule.

One call reads at most 20,000 rows, and then it gives the lock of the journal back. A record waits for that lock, so a long search cannot hold back the worlds for long.

### What the index costs

These numbers come from one run with a release build on a laptop with an Apple M4 Max. The journal file held 1 million lines of 80 characters in 4 worlds. The lines were made of English words, and some words were common: the most common word was in 30 % of the lines. One line in ten was a sent line. Each record was one transaction, as in the server.

| What | Time |
|---|---|
| A record of a line, on average | 85 microseconds |
| A record of a line, the median | 50 microseconds |
| A record of a line, 99 of 100 records | less than 1.3 milliseconds |
| A record of an event with no entry, on average | 26 microseconds |
| The start of the server with the move from the format 2 | 11 seconds |
| The start of the server on a file of the format 3 | 1.1 seconds |
| The first 100 lines for two common words | 2 milliseconds |
| Each later call for two common words | 4 milliseconds |
| The first 100 lines for the most common word | 0.5 milliseconds |
| A word that no line holds | 0.1 milliseconds |
| One call for a word of 2 characters that no line holds, 20,000 rows | 17 milliseconds |
| The whole journal for that word, in 51 calls | 0.8 seconds |
| The longest call: 20,000 lines hold each window, and none matches | 86 milliseconds |

So the index adds about 60 microseconds to a record, and the server records more than 10,000 lines a second. Some records take longer, because FTS5 then merges parts of the index.

The file of the format 2 had 299 MB, and the file of the format 3 had 386 MB. So the index is about as large as the text of the lines, which was 80 MB.

The longest call is a search text of common words in an order that no line holds. The index then gives 20,000 lines to one call, and the match rule refuses each one. The step of 20,000 rows is the limit of that case.

### What a search for IC lines costs

The journal stores no mark for an IC line. The server decides at each search with the configuration of that moment, so a changed rule also acts on older lines. The section [IC lines](/guides/configuration/#ic-lines) gives each condition.

A search for IC lines reads the lines of `main` from the journal. For each line, it first runs the exclude patterns and the line rules with `ic`. If they keep the line, it reads the events around it, to find a login, a command of the player, or the lines before and after an empty line. It reads these events in blocks of 1024 and keeps only the number, the time and the kind of each one. So lines that are near to each other share one read. A question reads at most 20,000 events on each side of a line. When a call read more than 100,000 events around its lines, it stops, and the next call goes on after that line.

Each read holds the lock of the journal. The matches and the decision run between the reads, without the lock.

The example `ic_search_cost` also measures five calls of a search. Each call reads from the newest line, with the step of 20,000 rows. These numbers come from a release build on a laptop with an Apple M4 Max. Each journal file held 1 million events of one world.

| Call | Time | Rows examined |
|---|---|---|
| 32 patterns that match no line, on lines of 80 characters, for 100 lines | 46 milliseconds | 100 |
| One pattern at the backtrack limit, on lines of 40 letters `a`, for 100 lines | 1031 to 1166 milliseconds | 100 |
| A pattern that drops each line, on lines of 80 characters, for 1 line | 254 milliseconds | 20,000 |
| A scene with poses, commands and their answers, for 100 lines | 44 milliseconds | 147 |
| A word in that scene that only the answers hold, for 100 lines | 351 to 396 milliseconds | 19,900 |

The second and the fifth time are the range of 30 runs. Each other time is the median of 5 runs. The rows are those of the search itself, without the events around the lines.

Most of the time of the first and the fourth call goes into the events around the lines. The program wrote each file at full speed, so the two seconds after a login hold more than 10,000 events, and the call reads them all. A real game sends far fewer lines in that time.

The pattern of the second call is `^(a|aa)+\1b`. On a line of 40 letters `a`, the match passes the backtrack limit of the engine and fails after about 15 milliseconds. A match that fails counts as no match, so the line stays. The call stops after the line with which its matches took more than 1000 milliseconds together. So the call judged 44 to 84 lines.

The third call asks for one line, and the pattern drops each line. So the server reads the journal again after each dropped line, 20,000 times in one call. One read takes about 12 microseconds.

The fifth call is the longest case of the events around the lines. The index gives 19,900 lines, each one is the answer to a command, and the call drops them all. It ends near the limit of 100,000 events.

A second thread appended lines to the journal while the second and the fifth call ran, with a pause of 1 millisecond between two appends. Before each run, it also appended for 1 second with no search.

| Appends | Runs | Longest wait of an append |
|---|---|---|
| While the second call ran | 30 | 40 milliseconds |
| Before it, with no search | 30 | 31 milliseconds |
| While the fifth call ran | 30 | 10 milliseconds |
| Before it, with no search | 30 | 11 milliseconds |

So a search makes an append wait no longer than the journal does by itself. The other direction has a limit: if a thread appends with no pause at all, it takes the lock again before the search can take it. The fifth call then took more than a minute. No game sends lines in that way.

To measure again, run `cargo run -p mu-core --release --locked --example ic_search_cost -- <directory> 30`. The program keeps its four journal files in the directory. The appended lines stay in the files, so delete the files before you measure the fourth call again.

## The hash chain

The genesis hash is the hash before the first event:

```text
genesis = SHA3-512("mu-journal-v3" || 0x00 || journal id)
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
5. `world_key`, 16 bytes
6. `kind`, a text
7. `source`, a text
8. `text`, a text
9. `time_ns`, a number
10. `depth`, a number
11. the count of the keys of the metadata, a number
12. each key and then its value, two texts, in the order of the bytes of the keys

The hash covers `seq`, so a deleted, added or moved row breaks the chain. The genesis covers the journal id, so the chain of one journal does not pass the check as the chain of another.

The hash covers the id of the world, and not the world name, so a rename breaks no hash. The check of the chain also refuses an event whose id has no row in `worlds`.

Two older chains exist, and the server keeps them only to check old data. In both, the fields 11 and 12 were the count of the stream names and each stream name.

- The formats 2 to 4 and the version 2 of a backup have the genesis text `mu-journal-v2`.
- The format 1 and the version 1 of a backup have the genesis text `mu-journal-v1`, and their field 5 was the world name as a text.

The owner chose SHA-3 over SHA-512. Speed does not matter at the rate of play. The later signatures with ML-DSA and the later encryption with ML-KEM use the Keccak family inside. SHA-3 also resists length extension.

A fixed byte layout replaced a standard encoding. Deterministic CBOR and JSON canonicalization are standards, but a claim of either needs a test for each clause, and each adds a crate. Protobuf is not canonical.

## The open of the file

The server opens the file in these steps. Each failure stops the start with status 1, and its error names the file and the cause.

1. The server makes the directory of the file with the mode 0700. It refuses a directory above the file that another user than root owns, or that the group or others can write with no sticky bit. Such a user can put another directory in its place.
2. The server takes the lock `<file>.lock`. If another server holds it, the error says that another server uses the journal.
3. The server refuses a symbolic link at the path of the file. A link can point the journal at a file that the user did not name. It also refuses a directory or another thing that is not a plain file, and changes nothing there.
4. The server refuses a `<file>-journal` that holds data. A journal file is always in WAL mode, so a rollback journal next to it is not part of the journal, and SQLite copies its pages into the file at the open.
5. If no file exists, or the file has zero bytes, the server refuses a `<file>-wal` that holds data, for the same reason. Then it sets up the new journal in `<file>.new` with the mode 0600. It runs each schema migration, writes the rows of `meta`, and renames `<file>.new` to the file. So a crash leaves no half-made journal, only a `<file>.new` that the next open makes again. If the file has an older format, the server moves it to the current format first.
6. The server gives the file the mode 0600 before SQLite opens it, so the WAL that SQLite makes gets the same mode.
7. The server sets `locking_mode = EXCLUSIVE`, and makes sure that SQLite kept it.
8. The server reads the application id, the format and the rows of `meta`. It refuses a file that is not a journal, and a row that is missing or does not read. The error names the row.
9. The server computes the chain again from the anchor. It refuses at the first event that does not read or whose hash does not match, as `event <n>`. It also refuses a chain that does not end at `last_seq` with `last_hash`.
10. The server sets the WAL mode, and makes sure that SQLite kept it. It gives the WAL the mode 0600.

The steps 8 and 9 write nothing. When the server refuses a file, SQLite does not copy the WAL into the file at the close. So a refused file and its WAL keep their bytes, also after a crash.

The check of a restart runs before the old server stops, so it cannot take the lock. It checks the directories, and it reads the first 100 bytes of the file: the mark of SQLite, the application id and the format. It does not compute the chain. A file of an older format passes, and the check does not move it. A file of a later format fails. A file that goes bad after the check stops the new start.

The server sets `locking_mode = EXCLUSIVE` before the first read. So SQLite keeps the WAL index in memory and makes no `-shm` file, and no other process can write the file while the server runs.

The server writes in WAL mode with `synchronous = NORMAL`. A crash of the process loses no recorded event. A crash of the system or a power loss can lose the last events since the last checkpoint, and does not damage the file.

## The move of an older format

The server moves a file of the format 1, 2, 3 or 4 to the format 5 at its open, with no flag and no question. It holds the lock of the file for the whole move. In the steps, `<n>` is the format of the old file. The move has these steps:

1. The server checks the chain of the old file by the rules of the format `<n>`. A chain that does not check stops the start, and the server writes nothing.
2. The server copies the WAL of the old file into the file, and closes it.
3. The server removes a `<file>.new` and a `<file>.format-<n>.part` that an earlier try left.
4. If a `<file>.format-<n>` exists, the server compares its bytes with the old file. If they differ, the start stops, and the error says to move the copy away. The server never replaces a copy.
5. The server copies the old file to `<file>.new`, and runs each migration that the file lacks there, in one transaction. The creation time, each event id and each origin stay. The journal id and each number stay too, if the move removes no event.
6. The server checks the chain of `<file>.new`. A good chain does not prove that the new file holds each event. So the server also compares the two files. It computes one SHA3-512 hash over the events of each file, without the prompts that the move removes. That hash covers each field but the number, the hash and the id of the world, which a move can change, and the streams, which the format 5 does not store. For an older file, it covers the metadata that its streams give. The two hashes, the counts and the numbers before the first event must be equal. The new file must hold no prompt with no visible text. The journal id must differ if a prompt went, and must be the same if none did. If a check fails, the move fails.
7. If no copy exists, the server copies the old file to `<file>.format-<n>.part` with the mode 0600, and renames it to `<file>.format-<n>`.
8. The server renames `<file>.new` to the file. This rename is the only step that changes the journal file.
9. The server writes one line to stderr. The line names the file, the two formats and the copy. If the move removed prompts, it also names their count.

The migration to the format 2 gives each world name a new id, and it writes each event with its new hash. The migration to the format 3 changes no event and no hash. It adds the index of the lines, and it fills the index from the events of the file.

The migration to the format 4 changes no table. It removes each prompt of a game with no visible text, such as a prompt of only a color code or of spaces. Older builds recorded these prompts, which a game can send to keep the connection open. This build drops them before the journal. If the file holds one, the migration deletes it, and gives the other events numbers with no gap from the first number of the file. It computes each hash again and fills the index again. It also gives the journal a new journal id, because a client that read the old numbers must read the journal from its start. The origin of each event still names the old journal id and the old number. If the file holds no such prompt, the migration changes nothing.

This is the one migration that removes events. The copy of the old file keeps them. A restore of a backup removes the same prompts by the same routine, and makes the same comparison.

The migration to the format 5 takes the streams out of the events. A line with the one stream `__player_names` gets the metadata `mu.reply` = `player_names`, and each other event gets no metadata. Each event gets a new hash. The old streams go into `line_streams`, with a fingerprint in `stream_rules` that no rules have. So the server judges each line again with the rules in use before it serves.

A file of an older format runs each migration that it lacks in one move.

A failure before step 8 leaves the journal file with the bytes of the old file, and the next start runs the move again. The move needs free space for three files of the size of the journal: the old file, the new file and the copy.

The server never deletes `<file>.format-<n>`. An older build of mu reads that copy, but it does not read the moved file. A copy of an earlier move stays too: after two moves, a directory can hold `<file>.format-2` and `<file>.format-3`.

An anchor above 0 keeps its hash, because the events before it are not in the file. The server cannot compute that hash again in the new encoding.

## What reads the file later

Later changes build these readers. Each one reads data that the file already holds.

| Reader | What it reads | Why the file is enough |
|---|---|---|
| Backup | Through the API: the header with the journal id and the anchor, then each event with its hash, as JSON Lines | A restore writes each row again and checks the chain from the anchor. The [backup guide](/guides/journal-backup/) tells how |
| Export | The events in order, the journal id and the anchor | Each row holds every field of an event and its hash. A reader computes the chain again |
| Import | An export | The ULID of each event finds a duplicate. An import gives each event a new number in the chain of the target, and keeps its origin |
| Archive by age | The events from the anchor to a number k | The archive is an export of that range. The file then sets `anchor_seq` to k and `anchor_hash` to the hash of k, and deletes the rows. The check already starts at the anchor |
| Text and HTML logs | The events of one world | The index `events_world` |
| Signatures | The hash of the last event | An ML-DSA signature over the journal id, a number and its hash signs each event up to that number |

A later change can also prove the history to a client. Each event on the stream can carry its hash, and the first message of a stream can carry the hash before its first event. Then a client knows that a resume continues the same history, and not only the same journal id. A server identity that a client can check, and an ML-DSA signature over the hash of the last event, can use the same chain. The file already holds each hash that this needs.

## The encryption of a backup

The journal file is plain text inside SQLite, and the mode of the file protects it. A backup leaves that place, so `mu journal backup` can encrypt it. The [backup guide](/guides/journal-backup/) tells how.

An encrypted backup is one file in the [age](https://age-encryption.org) format, and the crate `age` writes and reads it. The format is public and small, so a player can open a backup with the `age` tool and without mu. The verb does the encryption. The server and the API do not know about it.

The whole file is one encrypted stream, and not a JSON Lines file with encrypted lines. Encrypted lines are a format of our own that no other tool reads. They also show the count and the length of the events, and each line carries its own key data.

The verb encrypts the lines before it writes them to the temporary file. It holds at most one part of 64 KiB in the encryption at a time. So the plain text never reaches the disk, and the memory does not grow with the journal.

A backup uses public keys or a passphrase. A public key lets a script make backups on a machine that holds no secret. A passphrase serves a player with no key file. The format does not allow both in one file.

The keys are post-quantum only. A copy of a backup can lie for many years in a place that others read. So a key that a later quantum computer breaks is not enough. The `age` tool makes this kind by default, and the crate plans to turn off the encryption to the older kind. Support for the older keys can come later, and no file changes for it.

No option takes a secret as its value, because the process list shows the options. No environment variable gives one, because each child process inherits it.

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
- The program `age` for the backup: the player must install it, and the verb then depends on its version and its messages.
- `synchronous = FULL`: it writes each event to the disk before the append returns, and that delays every world.

## Source

The OpenSpec change `journal-on-disk` recorded it. The OpenSpec change `world-rename` recorded the format 2, the ids of the worlds and the move of an older format. The OpenSpec change `world-id` recorded that a world gets its id at its load. The OpenSpec change `search` recorded the format 3 and the index of the lines. The OpenSpec change `empty-prompt` recorded the format 4 and the comparison of a move. The OpenSpec change `journal-backup-age` recorded the encryption of a backup. The OpenSpec change `older-streams` recorded the format 5, the metadata and the tables of the streams.
