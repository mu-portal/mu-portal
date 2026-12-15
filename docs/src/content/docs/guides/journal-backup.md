---
title: Back up the journal
description: Write the journal of the server to a file, and put a backup in the place of a lost journal.
sidebar:
  order: 8
---

This guide tells how to make a backup of the journal, and how to restore it. The journal is the file where the server records each event of each world. A backup is a copy of that file as text. A restore puts a backup in the place of an empty journal.

The verbs talk to the server through its API, on the socket of the server. You do not need to stop the server for a backup.

## Make a backup

Run `mu journal backup` with the name of a new file:

```bash
mu journal backup ~/mu-backup.jsonl
```

The command prints the count of the events and the journal id:

```text
/home/aria/mu-backup.jsonl: 1342 events of the journal 01KCA6WZ4S8N7Q5Y3B2X1V0T9R
```

If no server runs, the command starts one, as the other verbs do. The backup holds each event up to the last event at the start of the command. An event that the server records later is not in it.

The command refuses these cases, and exits with status 1:

- A file, a link or a directory is already at the path. The command never replaces it.
- The server keeps its journal in memory, with `--journal-kind memory`.

The command writes the backup to a temporary file in the same directory. After the whole journal is in the file, the file gets its name. So a backup that fails leaves no file. The file has the mode 0600, because the events can hold what you typed.

## Restore a lost journal

A restore needs a server that waits for it, with an empty journal. Start the server with `--wait-for-restore`:

```bash
mu server --journal-file ~/.local/share/mu/journal.db --wait-for-restore
```

If the journal file does not exist, the server makes an empty one. If the file holds events, the server does not start, and exits with status 1. If you want the backup in the place of an old file, move the old file away first.

Then send the backup to the server:

```bash
mu journal restore ~/mu-backup.jsonl
```

The command prints the count of the events and the journal id of the backup:

```text
/home/aria/mu-backup.jsonl: 1342 events restored to the journal 01KCA6WZ4S8N7Q5Y3B2X1V0T9R
```

The restore never starts a server. A server that the command starts connects its worlds and records events, so it cannot take the restore. If no server answers, the command tells you to start one with `--wait-for-restore`.

The server checks each line before it changes the journal. If a line is bad, the server keeps its empty journal and still waits. The error names the number of the first bad line. These lines are bad:

- A line that is not JSON.
- A line that does not have the fields of its format.
- A header with another format, or with a version that this mu does not read.
- An event whose hash does not match the chain.
- An event of a version 2 backup with no `world_key`, or an event of a version 1 backup with one.
- A `world_key` that two world ids share, or a world id with two keys.
- A backup that ends before the last event of its header.

## While the server waits

A server that waits for a restore serves the API, but connects no world and records nothing. It refuses each connect with the code `failed_precondition`. This includes the worlds with `autoconnect`, a connect from a client, and a world that a reload adds.

When the restore ends, the server connects each world with `autoconnect`. The events that the server records then follow the events of the backup, in the same journal. Each client that reads the journal sees the restored journal from its start.

The flag holds only until the restore. After a restore, `mu server restart` starts the server again with the same flag. If the journal holds events, the new server does not wait. If the journal is still empty, the new server waits again. Remove the flag before the next start by hand, because a server with the flag refuses a journal with events.

A `mu server restart` before the restore keeps the wait, and keeps the worlds with `autoconnect`.

## What a backup holds

A backup is a JSON Lines file: one JSON object on each line. The first line is the header. Each other line is one event, in the order of the numbers.

The header holds the journal id and the creation time of the journal. It holds the first number, the last number and the hashes at both ends of the chain. It also holds `format`, `version` and the version of mu that made the backup.

Each event line holds each field of the event. These are its number, its id, its world, its kind, its source, its text, its time and its streams. It also holds the hash of the event in the chain. The time is a string of nanoseconds since 1970, so a reader that reads numbers as floating point does not round it.

A backup has the version 2. Each event line of the version 2 also holds `world_key`, the key of its world. The journal gives each world a key at its first event, and a rename of the world keeps the key. The hash of an event covers the key, and not the world id. The `world` of a line is the id of the world at the start of the backup.

The restored journal has the same journal id, the same numbers and the same hashes as the journal of the backup. So a client that read the old journal reads on from the next number. The file `crates/mu-cli/schemas/journal-backup-v2.schema.json` in the repository is the JSON Schema of the lines.

## A backup of the version 1

An older mu wrote backups of the version 1, with no `world_key`. `mu journal restore` still reads them. The server checks each line against the hash chain of the version 1. Then it gives each world id a new key, and writes the journal with new hashes. The journal id, the numbers, the event ids and each field of each event stay. The file `crates/mu-cli/schemas/journal-backup-v1.schema.json` is the JSON Schema of those lines.

A backup of the restored journal has the version 2. An older mu does not read a backup of the version 2.

Make a backup with the `mu` of the same build as the server. An older `mu` writes the events of a newer server as a backup of the version 1, and `mu journal restore` refuses that file.

## After an upgrade of mu

A new build of mu can change the format of the journal file. The server then moves the file to the new format at its next start. You do not run a command for this.

Before the move, the server checks the old file. After the move, it keeps a copy of the old file beside the journal, as `<file>.format-1` for a journal of the format 1. The server writes one line to stderr that names the journal, the two formats and the copy.

The move needs free disk space of three times the size of the journal file. If the move fails, the journal file is as it was, and the next start tries again.

Make a new backup after the move. A backup from before the move has the version 1. It still restores, but the restored journal gets new world keys and new hashes.

The server never deletes the copy. If you go back to the older build, move the journal file away and put the copy in its place. The older build does not read the moved file, and it does not have the events that the new build recorded. After you no longer need the older build, you can delete the copy.

A backup has no signature. The hashes show that the events agree with each other, but anyone who can write the file can make a new chain that also checks. Keep a backup where only you can write it, and restore only a backup that you made.
