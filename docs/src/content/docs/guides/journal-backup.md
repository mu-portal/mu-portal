---
title: Back up the journal
description: Write the journal of the server to a file, and put a backup in the place of a lost journal.
sidebar:
  order: 9
---

This guide tells how to make a backup of the journal, and how to restore it. The journal is the file where the server records each event of each world. A backup is a copy of that file as text, and you can encrypt it. A restore puts a backup in the place of an empty journal.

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

## Encrypt a backup

A backup is plain text if you give no option for the encryption. The mode 0600 protects the file only on your machine. So encrypt a backup that goes to a shared disk, a cloud folder or another machine.

An encrypted backup is one file in the format of [age](https://age-encryption.org), a tool for file encryption. The command encrypts the whole file, so it is not JSON Lines until you decrypt it. It does this before it writes the lines, so the plain text never reaches the disk. The name of the file changes nothing: without an option, `b.jsonl.age` is plain text.

A backup uses either keys or a passphrase, and not both. Use a key if you can. Nobody can guess a key, and a script that makes backups then needs no secret. Use a passphrase if you have no safe place for a key file. Make it long, because a person with a copy of the file can try many passphrases.

### With a key

Make a key with `age-keygen`, which comes with the `age` tool:

```bash
age-keygen -o mu-key.txt
age-keygen -y mu-key.txt > mu-recipients.txt
```

The file `mu-key.txt` holds the secret key, which opens the backup. The file `mu-recipients.txt` holds the public key, which only encrypts. Give the public key to the backup:

```bash
mu journal backup ~/mu-backup.jsonl.age --recipients-file mu-recipients.txt
```

A recipients file holds one public key on each line. The command skips an empty line and a line that starts with `#`. `--recipient` takes one public key as text. You can repeat both options and use them together. The secret key of each public key then opens the backup alone.

mu takes only post-quantum keys. Their public keys start with `age1pq1`, and their secret keys start with `AGE-SECRET-KEY-PQ-1`. The current `age-keygen` makes this kind. mu does not take an older age key, an SSH key or a key of an age plugin.

### With a passphrase

```bash
mu journal backup ~/mu-backup.jsonl.age --passphrase
```

The command asks for the passphrase two times and does not show it. If stdin is not a terminal, the command reads the passphrase as one line of stdin. `--passphrase` takes no value: a passphrase on the command line shows in the process list and in the error.

A backup with a passphrase uses 256 MiB of memory for a short time, which makes each guess expensive. A restore of that backup uses the same. A file of another tool can ask for more, up to 4 GiB.

### Keep the key safe

If you lose the secret key or the passphrase, nobody can open the backup. Keep the key in another place than the backup, because a person who has both can read your journal. Do one restore into a new journal file as a test, before you need the backup.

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

For an encrypted backup, see [Restore an encrypted backup](#restore-an-encrypted-backup).

A backup of an older mu can hold prompts of a game with no visible text, such as a prompt of only a color code. The restore leaves them out, and a second line names their count:

```text
/home/aria/mu-backup.jsonl: 1339 events restored to the journal 01KD0J3M7V5W9X2Y4Z6A8B1C3D
/home/aria/mu-backup.jsonl: left out 3 prompts with no visible text
```

The first line then counts the events that stay, and it names a new journal id. The backup file does not change.

The restore never starts a server. A server that the command starts connects its worlds and records events, so it cannot take the restore. If no server answers, the command tells you to start one with `--wait-for-restore`.

A server that does not wait refuses the restore, also if its journal is empty. Nothing changes then, and the command exits with status 1. These are the errors:

| Error | Cause | What to do |
|---|---|---|
| `the server does not wait for a restore: start it with mu server --wait-for-restore` | The server started without the flag, or it already took a restore | Stop the server, and start it with the flag |
| `the journal holds events` | The journal of the server is in use | If you want the backup in its place, disconnect each world, and stop the server with `mu server stop`. To end the sessions of connected worlds at once, use `mu server stop --force`. After the server stopped, move the journal file away, together with its `-wal` file if there is one, and start the server with the flag |
| `another restore of the journal runs` | Another command restores a backup into this server now | Wait for the other command. If it fails, send your backup again |

The server checks each line before it changes the journal. If a line is bad, the server keeps its empty journal and still waits. The error names the number of the first bad line. These lines are bad:

- A line that is not JSON.
- A line that does not have the fields of its format.
- A header with another format, or with a version that this mu does not read.
- An event whose hash does not match the chain.
- An event with no `world_key` in a backup of the version 2 or 3, or an event with one in a backup of the version 1.
- An event whose metadata has a key two times, or more than 4096 bytes.
- A `world_key` that two world names share, or a world name with two ids.
- A backup that ends before the last event of its header.

### An id that the journal cannot store

The journal keeps an id for each world. If a loaded world is not in the backup, the server gives it a new id after the restore. If the journal cannot store that id, for example because the disk is full, the command exits with status 1 and names the world:

```text
the restored journal is in place, but it cannot store the id of beta/bryn: database or disk is full. Remove the cause, and then start the server again with mu server restart
```

Your events are safe in the restored journal, but the server connects no world. Remove the cause, and then run `mu server restart`. Do not move the journal file away. Send the backup again only if the new server waits for a restore again.

The new server waits again if the restored journal holds no event. This happens for a backup with no event, and for a backup that holds only prompts with no visible text. Then restore the backup again, or stop the server and start it without the flag.

## Restore an encrypted backup

The command finds out by itself that a backup is encrypted. For a backup with a key, name the file of the secret key:

```bash
mu journal restore ~/mu-backup.jsonl.age --identity mu-key.txt
```

You can repeat `--identity`. One key that fits is enough. No option takes the secret key as text, because other users can see the options of a command in the process list.

The file can also be a pipe, so the secret key does not have to be on the disk. This example reads a key file that has a passphrase of its own:

```bash
age -d mu-key.txt.age | mu journal restore ~/mu-backup.jsonl.age --identity /dev/stdin
```

For a backup with a passphrase, give no option. After a server answers, the command asks for the passphrase one time. If stdin is not a terminal, the command reads one line of stdin. A plain file needs no passphrase. So if the command restores your encrypted backup and asks for nothing on a terminal, another file took its place.

If the command cannot open the backup, it exits with status 1. The server then keeps its empty journal and still waits. These are the errors:

| Error | Cause |
|---|---|
| `the backup is encrypted to a key: name the file of the secret key with --identity` | The backup needs a key, and you gave none |
| `no identity opens the backup, or the backup is damaged` | You gave another key, or the start of the file changed |
| `the passphrase is wrong or the backup is damaged` | You gave another passphrase, or the start of the file changed |
| `the backup is not encrypted, or its first bytes are damaged: a plain backup takes no --identity` | The file is a plain backup, it is empty, or its first bytes changed |
| `the backup has a passphrase, so it takes no --identity` | The backup needs a passphrase and not a key |
| `the backup is damaged or ends early` | The file changed after the backup, or a part of it is missing |
| `the backup is damaged, or a later version of age made it` | The first lines of the file changed, or mu does not know the format |
| `the passphrase of the backup has the work factor <n>, and mu accepts at most 22` | Another tool made the file with a very high cost for the passphrase |

If the first bytes of the file changed, the command takes the file for a plain backup. With no `--identity`, the error then names line 1.

You can also open an encrypted backup without mu. The `age` tool decrypts it to the lines of a plain backup:

```bash
age -d -i mu-key.txt ~/mu-backup.jsonl.age
```

For a backup with a passphrase, run `age -d` with no `-i`. The output is plain text, so do not send it to a file that others can read.

## While the server waits

A server that waits for a restore serves the API, but connects no world and records nothing. It refuses each connect with the code `failed_precondition`. This includes the worlds with `autoconnect`, a connect from a client, and a world that a reload adds.

When the restore ends, the server connects each world with `autoconnect`. The events that the server records then follow the events of the backup, in the same journal. Each client that reads the journal sees the restored journal from its start.

The flag holds only until the restore, and the server then refuses another one. After a restore, `mu server restart` starts the server again with the same flag. If the journal holds events, the new server does not wait. If the journal is still empty, the new server waits again. Remove the flag before the next start by hand, because a server with the flag refuses a journal with events.

A `mu server restart` before the restore keeps the wait, and keeps the worlds with `autoconnect`.

## What a backup holds

A backup is a JSON Lines file: one JSON object on each line. An encrypted backup holds the same lines inside the age file. The first line is the header. Each other line is one event, in the order of the numbers.

The header holds the journal id and the creation time of the journal. It holds the first number, the last number and the hashes at both ends of the chain. It also holds `format`, `version` and the version of mu that made the backup.

Each event line holds each field of the event. These are its number, its id, its world, its kind, its source, its text, its time and its metadata. It also holds the hash of the event in the chain. The time is a string of nanoseconds since 1970, so a reader that reads numbers as floating point does not round it.

This is an event line, on more than one line here so that you can read it:

```json
{
  "seq": 1,
  "id": "01KCA6WZ4S8N7Q5Y3B2X1V0T9S",
  "origin_journal": "01KCA6WZ4S8N7Q5Y3B2X1V0T9R",
  "origin_seq": 1,
  "world": "alpha/aria",
  "world_key": "<the id of the world, a ULID>",
  "kind": "line",
  "source": "game",
  "text": "Welcome, aria.",
  "time_ns": "1765000000123456789",
  "depth": 0,
  "metadata": {},
  "hash": "<128 hexadecimal digits>"
}
```

The metadata holds what mu knows about an event and cannot read from its text. Most events have none. A backup holds no streams, because the line rules decide them. After a restore, the rules of your server put each line into its streams.

A backup has the version 3. The field `world_key` holds the id of the world. The journal gives each world an id when the server loads the world, and a rename of the world keeps the id. The hash of an event covers the id, and not the world name. The `world` of a line is the name of the world at the start of the backup.

The restored journal has the same journal id, the same numbers and the same hashes as the journal of the backup. The rules of the new server give the lines their streams, so a client that read the old journal reads the restored one from its start. If the restore leaves out a prompt with no visible text, the restored journal has a new journal id, numbers with no gap and new hashes. Each event keeps its own id and each other field. The file `crates/mu-cli/schemas/journal-backup-v3.schema.json` in the repository is the JSON Schema of the lines.

## A backup of an older version

`mu journal restore` reads the versions 1, 2 and 3 of a backup.

A backup of the version 2 holds the streams of each event and no metadata. The server checks each line against the hash chain of the version 2, which covers the streams. Then it writes the journal with the world ids of the backup and with new hashes. It does not keep the streams, but it keeps the mark of a line that answers a hidden command of mu. The journal id, the numbers, the event ids and each other field stay. The file `crates/mu-cli/schemas/journal-backup-v2.schema.json` is the JSON Schema of those lines.

A backup of the version 1 holds the streams too, and it has no `world_key`. The server checks each line against the hash chain of the version 1. Then it gives each world name a new id, and writes the journal with new hashes. The journal id, the numbers, the event ids and each other field stay. If the backup holds a prompt with no visible text, the restore leaves it out, and the journal id and the numbers change too. The file `crates/mu-cli/schemas/journal-backup-v1.schema.json` is the JSON Schema of those lines.

A backup of the restored journal has the version 3. An older mu does not read a backup of the version 3.

If the server still runs an older build, a newer `mu` writes the backup in the version of that server. So you can make a backup before you restart the server after an upgrade. The other direction does not work: an older `mu` does not know the metadata of a newer server, and `mu journal restore` refuses the file that it writes.

## After an upgrade of mu

A new build of mu can change the format of the journal file. The server then moves the file to the new format at its next start. You do not run a command for this.

Before the move, the server checks the old file. After the move, it keeps a copy of the old file beside the journal. The name of the copy is `<file>.format-<n>`, where `<n>` is the format of the old file: `<file>.format-1` for a journal of the format 1, and `<file>.format-4` for a journal of the format 4. The server writes one line to stderr that names the journal, the two formats and the copy.

The move to the format 5 gives each event a new hash, because an event no longer holds its streams. The line rules in use then decide the streams of each line, also of each old line.

A move from the format 1, 2 or 3 also removes each prompt of a game with no visible text. If it removes one, the line names the count. The other events then get new numbers, and the journal gets a new journal id. The copy keeps the removed prompts. If the journal holds no such prompt, its journal id and its numbers stay.

The move needs free disk space of three times the size of the journal file. If the move fails, the journal file is as it was, and the next start tries again.

After a move, make a new backup. A backup from before the move still restores, but the restored journal gets new hashes. After a restore of a version 1 backup, the world ids are new too. If the restore removes a prompt with no visible text, it makes another new journal id.

The server never deletes the copy. If you go back to the older build, move the journal file away and put the copy in its place. The older build does not read the moved file, and it does not have the events that the new build recorded. After you no longer need the older build, you can delete the copy.

A backup has no signature, and the encryption adds none: anyone who has your public key can encrypt a file to it. The hashes show that the events agree with each other, but anyone who can write the file can make a new chain that also checks. Keep a backup where only you can write it, and restore only a backup that you made.
