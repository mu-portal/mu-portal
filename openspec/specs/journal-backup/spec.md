# journal-backup Specification

## Purpose

Defines the backup of the journal through the server API, to a JSON Lines file or to an age file that holds the same lines. It also defines the restore of a backup into the empty journal of a waiting server.

## Requirements

### Requirement: mu journal backup writes the journal to a file
`mu journal backup <file>` SHALL write the journal file of the server to `<file>`. With no option that encrypts it, `<file>` SHALL be JSON Lines: the header on the first line, and then one event on each line, in the order of the sequence numbers. The verb SHALL make `<file>` with the mode 0600, print `<file>: <n> events of the journal <journal id>` and exit with status 0. If no server runs, the verb SHALL start one, as the other verbs do.

#### Scenario: A backup of five events
- **GIVEN** a server with `--journal-file <dir>/j.db` and the fake world `alpha/aria` recorded events 1 to 5
- **WHEN** the user runs `mu journal backup <dir>/b.jsonl` on its socket
- **THEN** stdout is `<dir>/b.jsonl: 5 events of the journal <id>` and a line end, where `<id>` is the journal id of the first message of a stream
- **AND** `<dir>/b.jsonl` has the mode 0600 and holds 6 lines
- **AND** each event line holds the fields that the journal file holds for that event, with its hash

#### Scenario: An empty journal
- **GIVEN** a server with `--journal-file <dir>/j.db` and no world
- **WHEN** the user runs `mu journal backup <dir>/b.jsonl`
- **THEN** `<dir>/b.jsonl` holds only the header line, and the exit status is 0

### Requirement: A backup holds the events up to its start
A backup SHALL hold each event from the first kept event up to the last event at the start of the call. An event that the journal records later SHALL NOT be in it.

#### Scenario: Events during a backup
- **GIVEN** a journal file with events 1 to 5
- **WHEN** a backup starts, and the journal records event 6 before the backup ends
- **THEN** the backup holds events 1 to 5, and its header names 5 as the last event

### Requirement: The header of a backup names the journal
The header line SHALL hold these fields:

- `format`, with the text `mu-journal-backup`
- `version`, with the number 3
- `mu`, with the version of the server
- `journal_id`, as 26 characters
- `created_ms`, `anchor_seq` and `anchor_hash`
- `last_seq` and `last_hash`

A hash SHALL be 128 lowercase hexadecimal digits. `last_seq` and `last_hash` SHALL name the last event of the backup. With no event, they SHALL name the anchor.

#### Scenario: The header of a backup
- **GIVEN** a backup of a journal file with events 1 to 5
- **WHEN** a test reads its first line
- **THEN** `format` is `mu-journal-backup`, `version` is 3, `anchor_seq` is 0 and `last_seq` is 5
- **AND** `anchor_hash` is the genesis hash of the journal id, and `last_hash` is the hash of event 5

### Requirement: An event line holds each field of the event
Each event line SHALL hold these fields:

- `seq`, and `id` as a ULID of 26 characters
- `origin_journal` and `origin_seq`
- `world`, and `world_key` as a ULID of 26 characters
- `kind`, `source` and `text`
- `time_ns` and `depth`
- `metadata`, as an object of strings
- `hash`
 `time_ns` SHALL be a JSON string that holds a decimal integer, so that a reader does not round it. `world` SHALL be the name that the world has at the start of the backup.

#### Scenario: The time of an event
- **GIVEN** a backup of a journal file whose event 1 has the time 1765000000123456789 nanoseconds after the Unix epoch
- **WHEN** a test reads the line of event 1
- **THEN** `time_ns` is the string `"1765000000123456789"`

#### Scenario: A rename during a backup
- **GIVEN** a journal with events of `alpha/aria`, and a backup that read its head and its first page
- **WHEN** a caller renames `alpha/aria` to `beta/bryn`, and the backup reads its next page
- **THEN** each event of the next page has the `world` `alpha/aria`

#### Scenario: The world of an event after a rename
- **GIVEN** a journal file with events 1 to 5 of `alpha/aria`, and the user renamed `alpha/aria` to `beta/bryn`
- **WHEN** the user makes a backup, and a test reads its event lines
- **THEN** each line has the `world` `beta/bryn`, and each line has the same `world_key`

#### Scenario: The metadata of an event line
- **GIVEN** a journal file whose event 1 is the line `Bob waves.`, and whose event 2 is a line of a hidden reply with the metadata `mu.reply` = `player_names`
- **WHEN** the user makes a backup, and a test reads its event lines
- **THEN** the `metadata` of event 1 is `{}`, the `metadata` of event 2 is `{"mu.reply":"player_names"}`, and no line has the field `streams`

### Requirement: The repository defines the lines of a backup with a JSON Schema
The repository SHALL hold one JSON Schema file for each version of a backup, the versions 1, 2 and 3. The header line and each event line of each backup that the build writes SHALL match the schema file of the version 3.

#### Scenario: A backup matches its schema
- **GIVEN** a backup of a journal file with events of each kind and each source
- **WHEN** a test checks each line against the schema file of the version 3
- **THEN** each line matches

### Requirement: A backup refuses what it cannot write
IF `<file>` exists, THEN `mu journal backup` SHALL fail with an error that names `<file>`, and SHALL NOT change it. IF the server keeps its journal in memory, THEN the backup SHALL fail with an error that says so. IF a backup fails after it starts, THEN `<file>` SHALL NOT exist. Each failure SHALL exit with status 1.

#### Scenario: A file that exists
- **GIVEN** `<dir>/b.jsonl` holds the text `keep`
- **WHEN** the user runs `mu journal backup <dir>/b.jsonl`
- **THEN** stderr names `<dir>/b.jsonl`, the exit status is 1, and the file holds `keep`

#### Scenario: A memory journal
- **GIVEN** a server with `--journal-kind memory`
- **WHEN** the user runs `mu journal backup <dir>/b.jsonl` on its socket
- **THEN** stderr says that the server keeps its journal in memory, the exit status is 1, and no file `<dir>/b.jsonl` exists

#### Scenario: A stream that ends early
- **GIVEN** a backup whose stream ends with an error after the second event
- **WHEN** the verb writes the backup
- **THEN** the verb fails, and no file `<dir>/b.jsonl` exists

### Requirement: mu journal restore puts a backup in the place of an empty journal
`mu journal restore <file>` SHALL send the backup in `<file>` to the server. The server SHALL check the backup, and put a journal file with its events in the place of its journal, without each prompt with no visible text. The verb SHALL print `<file>: <n> events restored to the journal <journal id>` and exit with status 0, where `<n>` counts the events of the restored journal.

#### Scenario: A restore into a new journal
- **GIVEN** a backup `<dir>/b.jsonl` of a journal with events 1 to 5 and no prompt with no visible text, and a server with `--journal-file <dir>/new.db --wait-for-restore`
- **WHEN** the user runs `mu journal restore <dir>/b.jsonl` on its socket
- **THEN** stdout is `<dir>/b.jsonl: 5 events restored to the journal <id>` and a line end, where `<id>` is the journal id of the backup
- **AND** the first message of a new stream carries `<id>`, and the stream from sequence 1 gives the 5 events of the backup
- **AND** after the server restarts with `--journal-file <dir>/new.db`, a backup of it holds the same lines as `<dir>/b.jsonl` but the `mu` field of the header

### Requirement: A restore refuses a journal that holds events
IF the journal of the server holds an event, or kept an event before, THEN a restore SHALL fail. Its error SHALL say that the journal holds events, and the journal SHALL stay as it was. IF the server keeps its journal in memory, THEN a restore SHALL fail with an error that says so. Each failure SHALL exit with status 1.

#### Scenario: A journal with events
- **GIVEN** a server whose journal file holds events 1 to 3
- **WHEN** the user runs `mu journal restore <dir>/b.jsonl`
- **THEN** stderr says that the journal holds events, the exit status is 1
- **AND** a stream from sequence 1 gives the same 3 events and the same journal id as before

#### Scenario: A memory journal refuses a restore
- **GIVEN** a server with `--journal-kind memory`
- **WHEN** the user runs `mu journal restore <dir>/b.jsonl`
- **THEN** stderr says that the server keeps its journal in memory, and the exit status is 1

### Requirement: A refused backup names its first bad line
The error of a refused backup SHALL name the line number of the first bad line. For a backup that ends before `last_seq`, it SHALL say so.

#### Scenario: The line of a bad hash
- **GIVEN** a backup of events 1 to 5 in which the hash of event 2 is changed
- **WHEN** the user runs `mu journal restore` with it on a server that waits for a restore
- **THEN** stderr names line 3

### Requirement: mu journal restore starts no server
IF no server answers, THEN `mu journal restore` SHALL fail and SHALL start no server. Its error SHALL say to start the server with `--wait-for-restore`, and the exit status SHALL be 1.

#### Scenario: No server runs
- **GIVEN** no server listens on the socket
- **WHEN** the user runs `mu journal restore <dir>/b.jsonl`
- **THEN** stderr names `--wait-for-restore`, the exit status is 1, and no server listens on the socket

### Requirement: A server can wait for a restore
`mu server --wait-for-restore` SHALL serve the API and connect no world until a restore ends. Until then, the server SHALL refuse each connect with the code `failed_precondition` and a message that says that the server waits for a restore. This SHALL hold for a connect at the start, a `Connect` call, and a world that an add or a reload brings with `autoconnect`.

#### Scenario: An autoconnect world waits
- **GIVEN** the world `alpha/aria` has `autoconnect = true` and its fake game listens
- **WHEN** a server starts with `--journal-file <dir>/new.db --wait-for-restore`
- **THEN** the game gets no connection, and `ListWorlds` holds `alpha/aria` as disconnected
- **AND** a `Connect` call for `alpha/aria` fails with `failed_precondition`

### Requirement: The worlds connect after a restore
When a restore ends, a server that waits for it SHALL connect each world with `autoconnect`. A failed restore SHALL leave the server waiting.

#### Scenario: The worlds connect after a restore
- **GIVEN** a server with `--wait-for-restore`, and the world `alpha/aria` with `autoconnect = true`
- **WHEN** the user restores a backup into it
- **THEN** the game of `alpha/aria` gets a connection

### Requirement: A wait for a restore needs a journal with no events
IF the journal file holds events, THEN a start with `--wait-for-restore` SHALL exit with status 1. Its error SHALL say that the journal holds events.

#### Scenario: A wait on a journal with events
- **GIVEN** `<dir>/j.db` is a journal file with events 1 to 3
- **WHEN** the user runs `mu server --journal-file <dir>/j.db --wait-for-restore`
- **THEN** stderr says that the journal holds events, and the exit status is 1

### Requirement: A restart keeps the wait only while the journal is empty
`mu server restart` SHALL keep `--wait-for-restore`. IF the journal holds events at the restart, THEN the new server SHALL not wait. A restart while the server waits SHALL keep the `autoconnect` of each world.

#### Scenario: A restart after a restore does not wait
- **GIVEN** a server with `--wait-for-restore` and the world `alpha/aria` with `autoconnect = true`, after a restore of a backup with events 1 to 5
- **WHEN** the user runs `mu server restart --force`
- **THEN** the game of `alpha/aria` gets a connection from the new server

#### Scenario: A restart while the server waits keeps the autoconnect
- **GIVEN** a server with `--wait-for-restore` and the world `alpha/aria` with `autoconnect = true`
- **WHEN** the user runs `mu server restart`, then restores a backup into the new server
- **THEN** the new server waits until the restore, and then the game of `alpha/aria` gets a connection

### Requirement: A restore ends each open stream
After a restore, the server SHALL end each stream that was open before it. A client that subscribes again SHALL get the journal id of the restored journal in the first message.

#### Scenario: A client sees the restored journal
- **GIVEN** a client subscribed to a server that waits for a restore, and read the journal id of the empty journal
- **WHEN** the user restores a backup with no prompt into the server
- **THEN** the stream of the client ends, and the first message of its next stream carries the journal id of the backup

### Requirement: An encrypted backup is an age file with the lines of a plain backup
WHERE the user gives `--recipient`, `--recipients-file` or `--passphrase`, `mu journal backup` SHALL write `<file>` as an age file in the binary form. The text inside it SHALL be the header line and the event lines of a plain backup. The mode of `<file>`, the line on stdout and the refusals SHALL be the same as for a plain backup.

#### Scenario: An encrypted backup of an empty journal
- **GIVEN** a server with `--journal-file <dir>/j.db` and no world, and a public key
- **WHEN** the user runs `mu journal backup <dir>/b.age --recipient <key>`
- **THEN** the exit status is 0, and the text that the secret key decrypts from `<dir>/b.age` is one header line with the `version` 3

#### Scenario: An encrypted backup to a file that exists
- **GIVEN** `<dir>/b.age` holds the text `keep`
- **WHEN** the user runs `mu journal backup <dir>/b.age --passphrase` on a terminal
- **THEN** the terminal shows `<dir>/b.age` and no prompt, the exit status is 1, and the file holds `keep`

### Requirement: A backup can be encrypted to public keys
WHERE the user gives `--recipient <key>` or `--recipients-file <file>`, `mu journal backup` SHALL encrypt the backup to each given post-quantum age key. Each option can repeat, and the two can go together. In a recipients file, each line SHALL be one key. The verb SHALL skip an empty line and a line that starts with `#`. The secret key of each given key SHALL open the backup.

#### Scenario: A backup for the key of a recipients file
- **GIVEN** a journal with events 1 to 5, and a file `<dir>/keys.txt` with a comment line, an empty line and one public key
- **WHEN** the user runs `mu journal backup <dir>/b.age --recipients-file <dir>/keys.txt`
- **THEN** stdout is `<dir>/b.age: 5 events of the journal <id>` and a line end, and `<dir>/b.age` has the mode 0600
- **AND** the text that the secret key decrypts from `<dir>/b.age` equals a plain backup of the same journal

#### Scenario: A backup for two keys
- **GIVEN** a journal with events 1 to 5 and two keys
- **WHEN** the user runs `mu journal backup` with one key in `--recipient` and the other in `--recipients-file`
- **THEN** each of the two secret keys alone decrypts the backup

### Requirement: A backup can be encrypted with a passphrase
WHERE the user gives `--passphrase`, `mu journal backup` SHALL encrypt the backup with a passphrase. On a terminal, it SHALL ask for the passphrase two times and SHALL NOT show it. Otherwise it SHALL read one line of stdin. IF the passphrase is empty or the two answers differ, THEN the verb SHALL exit with status 1 and make no file.

#### Scenario: A passphrase on stdin
- **GIVEN** a journal with events 1 to 5
- **WHEN** the user runs `mu journal backup <dir>/b.age --passphrase` with the line `made-up phrase` on stdin
- **THEN** the exit status is 0, and the passphrase `made-up phrase` decrypts `<dir>/b.age` to the lines of a plain backup

#### Scenario: A passphrase on a terminal
- **WHEN** the user runs `mu journal backup <dir>/b.age --passphrase` on a terminal and gives the same passphrase at the two prompts
- **THEN** the exit status is 0, and the terminal does not show the passphrase

#### Scenario: Two answers that differ
- **WHEN** the user runs the verb with `--passphrase` on a terminal and gives two different answers
- **THEN** the exit status is 1, and no file `<dir>/b.age` exists

#### Scenario: An empty passphrase
- **WHEN** the user runs the verb with `--passphrase` and an empty stdin
- **THEN** stderr says that stdin gave no passphrase, the exit status is 1, and no file `<dir>/b.age` exists

#### Scenario: A passphrase and a key
- **WHEN** the user runs the verb with `--passphrase` and one of `--recipient` and `--recipients-file`
- **THEN** stderr names the two options, and the exit status is 2

### Requirement: The plain text of an encrypted backup never reaches the disk
WHILE an encrypted backup runs, each file that `mu journal backup` writes SHALL hold only age data. The verb SHALL write the data as the events arrive, and SHALL NOT hold the whole journal in memory. IF the backup fails after it starts, THEN the verb SHALL leave no file.

#### Scenario: The file during a backup
- **GIVEN** an encrypted backup whose stream gave 1 MiB of events with the text `marker` and did not end yet
- **WHEN** a test reads each file of the target directory
- **THEN** the one file there starts with `age-encryption.org/v1`, holds at least 512 KiB, and does not hold `marker`

#### Scenario: An encrypted stream that ends early
- **GIVEN** an encrypted backup whose stream ends with an error after the second event
- **WHEN** the verb writes the backup
- **THEN** the verb fails, and the target directory holds no file

### Requirement: A backup refuses a key that it cannot use
IF a given key is not a post-quantum age public key, or a recipients file cannot be read or holds no key, THEN `mu journal backup` SHALL exit with status 1. It SHALL make no file and start no server. The error SHALL name `--recipient`, or the recipients file with the number of the bad line. It SHALL NOT show the text that the user gave as a key.

#### Scenario: A secret key in the place of a public key
- **GIVEN** no server listens on the socket
- **WHEN** the user runs `mu journal backup <dir>/b.age --recipient <secret key>`
- **THEN** stderr names `--recipient` and `age1pq1`, and does not hold the secret key
- **AND** the exit status is 1, no file `<dir>/b.age` exists, and no server listens on the socket

#### Scenario: A bad line in a recipients file
- **GIVEN** `<dir>/keys.txt` holds a public key on line 1 and a classic age public key on line 2
- **WHEN** the user runs the verb with `--recipients-file <dir>/keys.txt`
- **THEN** stderr names `<dir>/keys.txt` and line 2, and does not hold the text of line 2, and the exit status is 1

#### Scenario: A recipients file that does not exist
- **GIVEN** no file `<dir>/none.txt` exists, and no server listens on the socket
- **WHEN** the user runs the verb with `--recipients-file <dir>/none.txt`
- **THEN** stderr names `<dir>/none.txt`, the exit status is 1, no file `<dir>/b.age` exists, and no server listens on the socket

#### Scenario: A secret key in the place of a recipients file
- **WHEN** the user runs the verb with `--recipients-file <secret key>`
- **THEN** stderr names `--recipients-file` and does not hold the secret key, and the exit status is 1

#### Scenario: A recipients file with no key
- **GIVEN** `<dir>/keys.txt` holds only a comment line
- **WHEN** the user runs the verb with `--recipients-file <dir>/keys.txt`
- **THEN** stderr names `<dir>/keys.txt` and says that it holds no key, and the exit status is 1

### Requirement: A restore detects an encrypted backup
`mu journal restore <file>` SHALL find out from the start of `<file>` that it is an age file, in the binary form or in the text form of age. It SHALL then send the decrypted lines to the server, under the same rules as the lines of a plain backup. It SHALL read each other file as a plain backup.

#### Scenario: The text form of age
- **GIVEN** an encrypted backup of events 1 to 5 in the text form of age, and a server that waits for a restore
- **WHEN** the user restores it with its secret key
- **THEN** stdout is `<file>: 5 events restored to the journal <id>` and a line end

#### Scenario: An encrypted backup of the version 1
- **GIVEN** an age file that holds the lines of a version 1 backup of events 1 to 5, and a server that waits for a restore
- **WHEN** the user restores it with its secret key
- **THEN** stdout says that 5 events are restored, and the exit status is 0

#### Scenario: A changed text inside an encrypted backup
- **GIVEN** an age file that holds a backup of events 1 to 5 in which the text of event 3 is changed
- **WHEN** the user restores it with its secret key
- **THEN** stderr names line 4, the exit status is 1, and the server still waits for a restore with an empty journal

### Requirement: A restore reads the secret key from a file
WHERE the user gives `--identity <file>`, `mu journal restore` SHALL open the backup with the post-quantum secret keys in that file, one key on each line. It SHALL skip an empty line and a line that starts with `#`. The option can repeat, and one matching key is enough. `<file>` can be a pipe.

#### Scenario: A restore with an identity file
- **GIVEN** a backup of events 1 to 5 for a public key, and a server that waits for a restore
- **WHEN** the user runs `mu journal restore <dir>/b.age --identity <dir>/key.txt` with the secret key in `<dir>/key.txt`
- **THEN** stdout is `<dir>/b.age: 5 events restored to the journal <id>` and a line end
- **AND** a plain backup of the server holds the lines that a plain backup of the first journal holds

#### Scenario: The second identity file matches
- **WHEN** the user gives two `--identity` options, and only the key of the second file opens the backup
- **THEN** the restore ends with status 0

#### Scenario: A secret key from a pipe
- **WHEN** the user runs the verb with `--identity /dev/stdin` and the secret key comes through a pipe on stdin
- **THEN** the restore ends with status 0

### Requirement: A restore asks for the passphrase of a backup
WHEN `<file>` is encrypted with a passphrase and a server answers, `mu journal restore` SHALL ask for the passphrase one time. On a terminal, it SHALL NOT show the passphrase. Otherwise it SHALL read one line of stdin. IF no server answers, THEN the verb SHALL fail and ask nothing.

#### Scenario: A passphrase for a restore on stdin
- **GIVEN** a backup of events 1 to 5 with the passphrase `made-up phrase`, and a server that waits for a restore
- **WHEN** the user runs `mu journal restore <dir>/b.age` with the line `made-up phrase` on stdin
- **THEN** stdout says that 5 events are restored, and the exit status is 0

#### Scenario: A passphrase for a restore on a terminal
- **WHEN** the user runs the verb on a terminal and gives the passphrase at its one prompt
- **THEN** the exit status is 0, and the terminal does not show the passphrase

#### Scenario: An empty passphrase for a restore
- **WHEN** the user runs the verb on a backup with a passphrase and an empty stdin
- **THEN** stderr says that stdin gave no passphrase, and the exit status is 1

#### Scenario: No server for a passphrase
- **GIVEN** a backup with a passphrase, and no server listens on the socket
- **WHEN** the user runs the verb on a terminal
- **THEN** the terminal shows `--wait-for-restore` and no prompt, and the exit status is 1

### Requirement: A restore says why it cannot open a backup
IF the keys of the user do not fit the backup, THEN `mu journal restore` SHALL exit with status 1 and name the cause and the file. The server SHALL keep its journal and go on waiting. The causes are a missing `--identity`, an identity that does not match, a wrong passphrase, `--identity` with a backup that needs none, and an identity file that does not read or holds no key. The error SHALL NOT show a secret key.

#### Scenario: No identity
- **GIVEN** a backup for a public key
- **WHEN** the user runs `mu journal restore <dir>/b.age` with no `--identity`
- **THEN** stderr names `--identity`, and the exit status is 1

#### Scenario: Another identity
- **GIVEN** a backup for a public key, and `<dir>/other.txt` with another secret key
- **WHEN** the user runs the verb with `--identity <dir>/other.txt`
- **THEN** stderr says that no identity opens the backup, the exit status is 1, and the server still waits for a restore with an empty journal

#### Scenario: A wrong passphrase
- **GIVEN** a backup with the passphrase `made-up phrase`
- **WHEN** the user runs the verb with the line `another phrase` on stdin
- **THEN** stderr says that the passphrase is wrong or the backup is damaged, the exit status is 1, and the server still waits for a restore with an empty journal

#### Scenario: An identity for a plain backup
- **WHEN** the user runs the verb on a plain backup with `--identity <dir>/key.txt`
- **THEN** stderr says that the backup is not encrypted, and the exit status is 1

#### Scenario: An identity for a passphrase backup
- **WHEN** the user runs the verb on a backup with a passphrase, with `--identity <dir>/key.txt`
- **THEN** stderr says that the backup has a passphrase, and the exit status is 1

#### Scenario: A bad identity file
- **GIVEN** `<dir>/bad.txt` holds the text `not-a-key` on line 2
- **WHEN** the user runs the verb with `--identity <dir>/bad.txt`
- **THEN** stderr names `<dir>/bad.txt` and line 2 and does not hold `not-a-key`, and the exit status is 1

#### Scenario: An identity file that does not exist
- **WHEN** the user runs the verb with `--identity <dir>/missing.txt`, and no such file exists
- **THEN** stderr names `<dir>/missing.txt`, and the exit status is 1

#### Scenario: A secret key in the place of an identity file
- **WHEN** the user runs the verb with `--identity <secret key>`
- **THEN** stderr names `--identity` and does not hold the secret key, and the exit status is 1

#### Scenario: An identity file with no key
- **GIVEN** `<dir>/none.txt` holds only a comment line
- **WHEN** the user runs the verb with `--identity <dir>/none.txt`
- **THEN** stderr names `<dir>/none.txt` and says that it holds no identity, and the exit status is 1

### Requirement: A restore refuses a damaged encrypted backup
IF the header of an age file is damaged, or its text is changed or ends early, THEN `mu journal restore` SHALL exit with status 1. The server SHALL keep its journal as it was and go on waiting, also when it already got each event. For damage after the header, the error SHALL say that the backup is damaged or ends early.

#### Scenario: A changed byte
- **GIVEN** an encrypted backup of events 1 to 5 with one changed byte in its last 100 bytes
- **WHEN** the user restores it with its secret key
- **THEN** stderr says that the backup is damaged or ends early, the exit status is 1, and the server still waits for a restore with an empty journal

#### Scenario: Damage after good lines
- **GIVEN** an encrypted backup of more than 64 KiB, with a changed byte in its last 100 bytes and its first lines intact
- **WHEN** the user restores it with its secret key
- **THEN** stderr says that the backup is damaged or ends early, the exit status is 1, and the server still waits for a restore with an empty journal

#### Scenario: Damage after the last event
- **GIVEN** an encrypted backup of events 1 to 5 whose text ends at the end of a 64 KiB part, with one byte added to the age file
- **WHEN** the user restores it with its secret key
- **THEN** stderr says that the backup is damaged or ends early, the exit status is 1, and the server still waits for a restore with an empty journal

#### Scenario: An encrypted backup that ends early
- **GIVEN** an encrypted backup with its last 20 bytes removed, and one of more than 64 KiB with its whole last part removed
- **WHEN** the user restores each one with its secret key
- **THEN** stderr says that the backup is damaged or ends early, the exit status is 1, and the server still waits for a restore with an empty journal

#### Scenario: An encrypted backup cut in its header
- **GIVEN** the first 100 bytes of an encrypted backup
- **WHEN** the user restores it with its secret key
- **THEN** the exit status is 1, and the server still waits for a restore with an empty journal

### Requirement: A restore leaves out each prompt with no visible text
WHEN a backup holds a prompt of a game with no visible text, a restore SHALL check the chain of the whole backup and SHALL then leave that prompt out. The other events SHALL keep their order, their ids, their origins, their worlds and each other field. They SHALL get sequence numbers with no gap and new hashes, and the journal SHALL get a new journal id. A second line on stdout SHALL be `<file>: left out <m> prompts with no visible text`.

#### Scenario: A restore of a backup with empty prompts
- **GIVEN** a version 2 backup `<dir>/b.jsonl` of a journal with the journal id `<id>` and events 1 to 7, and the events 2, 5 and 7 are prompts with no visible text
- **AND** a server with `--journal-file <dir>/new.db --wait-for-restore`
- **WHEN** the user runs `mu journal restore <dir>/b.jsonl` on its socket
- **THEN** the first line on stdout is `<dir>/b.jsonl: 4 events restored to the journal <new>`, where `<new>` is not `<id>`
- **AND** the second line is `<dir>/b.jsonl: left out 3 prompts with no visible text`, and the exit status is 0
- **AND** a stream from sequence 1 carries `<new>` and gives the old events 1, 3, 4 and 6 as events 1 to 4
- **AND** after a restart of the server on `<dir>/new.db`, the start passes the check of the chain

#### Scenario: A restore that leaves out one prompt
- **GIVEN** a backup `<dir>/b.jsonl` in which one event is a prompt with no visible text
- **WHEN** the user restores it
- **THEN** the second line on stdout is `<dir>/b.jsonl: left out 1 prompt with no visible text`

#### Scenario: A backup of only empty prompts
- **GIVEN** a backup with three events, each a prompt with no visible text
- **WHEN** the server restores it
- **THEN** the restore succeeds, and the journal holds no event

#### Scenario: A changed empty prompt
- **GIVEN** that backup, in which the user changed the text of event 2 to two spaces
- **WHEN** the user runs `mu journal restore` with it on a server that waits for a restore
- **THEN** stderr names line 3, the exit status is 1, and the server still waits for a restore with an empty journal

#### Scenario: A version 1 backup with empty prompts
- **GIVEN** a version 1 backup of events 1 to 3, and event 2 is a prompt of only ESC `[0m`
- **WHEN** the server restores it
- **THEN** the journal holds the old events 1 and 3 as events 1 and 2, with a new journal id

### Requirement: A restore needs a server that waits for it
IF the server does not wait for a restore and its journal file holds no event, THEN it SHALL refuse a restore with the code `failed_precondition` and an error that names `--wait-for-restore`. The journal SHALL stay as it was. This SHALL hold for a server that started without the flag, and for one that released its worlds after a restore.

#### Scenario: A server that started without the flag
- **GIVEN** a server with `--journal-file <dir>/new.db`, whose journal holds no event
- **WHEN** the user runs `mu journal restore <dir>/b.jsonl`
- **THEN** stderr names `--wait-for-restore`, and the exit status is 1
- **AND** the journal id of the server is the same as before, and the directory holds no `new.db.new`

#### Scenario: A server with events names no flag
- **GIVEN** a server that started without the flag, whose journal file holds events 1 to 3
- **WHEN** the user runs `mu journal restore <dir>/b.jsonl`
- **THEN** stderr says that the journal holds events and does not name `--wait-for-restore`, and the exit status is 1

#### Scenario: A second restore after a backup with no event
- **GIVEN** a server that started with `--wait-for-restore`, and the user restored a backup with no event into it
- **WHEN** the user runs `mu journal restore <dir>/b.jsonl`
- **THEN** stderr names `--wait-for-restore`, the exit status is 1, and the journal holds no event

### Requirement: One restore runs at a time
WHILE a restore runs, from the header of its backup until the server releases its worlds, the server SHALL refuse each other restore, and the first one SHALL go on. The code SHALL be `aborted`, with an error that says that another restore runs. IF the journal already holds the events of the first backup, THEN the code SHALL be `failed_precondition`, with an error that says that the journal holds events. WHEN a restore ends early, the server SHALL take another one.

#### Scenario: A restore during an upload
- **GIVEN** a server that waits for a restore, and a client that sent the header of a backup and no event yet
- **WHEN** another client starts a restore
- **THEN** the second call fails with `aborted`
- **AND** when the first client sends the events, its restore ends with the count of the events

#### Scenario: A restore between the swap and the release
- **GIVEN** a server that waits for a restore, and a restore of a backup with no event replaced the journal, and the server did not release its worlds yet
- **WHEN** another client starts a restore
- **THEN** the second call fails with `aborted`

#### Scenario: A restore after the swap of a backup with events
- **GIVEN** a server that waits for a restore, and a restore of a backup with 3 events replaced the journal, and the server did not release its worlds yet
- **WHEN** another client starts a restore
- **THEN** the second call fails with `failed_precondition`, and its error says that the journal holds events

#### Scenario: A client that leaves during its upload
- **GIVEN** a server that waits for a restore, and a client that sent the header of a backup and then left
- **WHEN** another client restores a backup
- **THEN** the restore ends with the count of the events

### Requirement: A restore says that the journal cannot store an id
IF the journal cannot store the id of a world after a restore put the backup in its place, THEN the restore SHALL fail. Its error SHALL name each such world and say that the restored journal is in place and that the person starts the server again. The server SHALL connect no world.

#### Scenario: Two worlds that the backup does not hold
- **GIVEN** a server that waits for a restore, with the worlds `alpha/aria`, `beta/bryn` and `gamma/gil`, and a journal that cannot store a new id after the restore
- **WHEN** the user restores a backup that holds only `alpha/aria`
- **THEN** the call fails with `internal`, and the error names `beta/bryn` and then `gamma/gil`, and not `alpha/aria`
- **AND** a `Connect` call for `alpha/aria` fails with `failed_precondition`
- **AND** `ListWorlds` gives `alpha/aria` the id that the backup holds

### Requirement: A restored journal has the identity of its backup
WHERE the backup holds no prompt with no visible text, the restored journal SHALL have the journal id, the creation time, the anchor, the sequence numbers, the event ids and the origins of the backup. For a version 3 backup, it SHALL also have the world ids and the hashes of the backup. For a version 2 backup, it SHALL have its world ids and new hashes. For a version 1 backup, both SHALL be new. The next start of the server on the restored file SHALL pass the check of the chain.

#### Scenario: The journal goes on after a restore
- **GIVEN** a journal restored from a backup of events 1 to 5
- **WHEN** the fake world `alpha/aria` records an event
- **THEN** the event has the sequence number 6, and the next start of the server passes the check of the chain

#### Scenario: A restored world keeps its id
- **GIVEN** a version 3 backup in which each event of `alpha/aria` has the id `<id>` of the world in the field `world_key`
- **AND** the user restored that backup into a server, and the fake world `alpha/aria` of that server then recorded a new event
- **WHEN** the user runs `mu journal backup <dir>/b2.jsonl` on the socket of that server
- **THEN** the line of the new event in `<dir>/b2.jsonl` has the same `<id>` in the field `world_key`

### Requirement: A restore refuses a backup that fails its check
IF one of these conditions is true, THEN the server SHALL refuse the backup and keep its journal as it was:

- A line is not JSON.
- A line does not have the fields of its format.
- The header names another `format`, or a `version` that the server does not read.
- A hash does not match the chain from the anchor.
- The last event does not equal `last_seq` and `last_hash` of the header.
- Two lines give one `world_key` two world names, or one world name two ids.

The verb SHALL exit with status 1.

#### Scenario: A changed text
- **GIVEN** a backup of events 1 to 5 in which the user changed the text of event 3
- **WHEN** the user runs `mu journal restore` with it on a server that waits for a restore
- **THEN** stderr names line 4, the exit status is 1, and the server still waits for a restore with an empty journal

#### Scenario: A backup that ends early
- **GIVEN** a backup of events 1 to 5 with its last line removed
- **WHEN** the user runs `mu journal restore` with it on a server that waits for a restore
- **THEN** stderr says that the backup ends before event 5, and the exit status is 1

#### Scenario: A later version
- **GIVEN** a backup whose header has `version` 4
- **WHEN** the user runs `mu journal restore` with it on a server that waits for a restore
- **THEN** stderr names line 1 and the version 4, and the exit status is 1

#### Scenario: A line that is not JSON
- **GIVEN** a backup whose third line is `{"seq":`
- **WHEN** the user runs `mu journal restore` with it on a server that waits for a restore
- **THEN** stderr names line 3, and the exit status is 1

#### Scenario: A version 2 line with no world id
- **GIVEN** a version 2 backup `<dir>/bad.jsonl` with the header on line 1 and the events 1 to 5 on the lines 2 to 6, in which the user removed the field `world_key`, which holds the id of the world, from event 3
- **AND** a server that waits for a restore, with an empty journal
- **WHEN** the user runs `mu journal restore <dir>/bad.jsonl` on its socket
- **THEN** stderr names line 4, and the exit status is 1
- **AND** the server still waits for a restore with an empty journal

#### Scenario: A version 1 line with a world id
- **GIVEN** a version 1 backup `<dir>/bad.jsonl` with the header on line 1 and the events 1 to 5 on the lines 2 to 6, and no line of the version 1 has the field `world_key`
- **AND** the user added the field `world_key` with the id of a world to event 3
- **AND** a server that waits for a restore, with an empty journal
- **WHEN** the user runs `mu journal restore <dir>/bad.jsonl` on its socket
- **THEN** stderr names line 4, and the exit status is 1
- **AND** the server still waits for a restore with an empty journal

#### Scenario: A world id with two names
- **GIVEN** a version 2 backup `<dir>/bad.jsonl` with the header on line 1 and the events 1 to 5 on the lines 2 to 6, and each event has the world `alpha/aria` and the same id in the field `world_key`
- **AND** the user changed the field `world` of event 3 to `beta/bryn` and kept its `world_key`
- **AND** a server that waits for a restore, with an empty journal
- **WHEN** the user runs `mu journal restore <dir>/bad.jsonl` on its socket
- **THEN** stderr names line 4 and the worlds `alpha/aria` and `beta/bryn`, and the exit status is 1
- **AND** the server still waits for a restore with an empty journal

### Requirement: A restore reads a version 1 backup
`mu journal restore` SHALL read a backup whose header has `version` 1. The server SHALL check each line of it against the hash chain of the journal format 1. It SHALL then write a journal of the current format, with a new world id for each world name of the backup. IF a line does not check, THEN the server SHALL refuse the backup, as for the version 3.

#### Scenario: A restore of a version 1 backup
- **GIVEN** a version 1 backup `<dir>/b1.jsonl` of a journal with the journal id `<id>` and events 1 to 5 of `alpha/aria` and `beta/bryn`
- **AND** a server with `--journal-file <dir>/new.db --wait-for-restore`
- **WHEN** the user runs `mu journal restore <dir>/b1.jsonl` on its socket
- **THEN** stdout is `<dir>/b1.jsonl: 5 events restored to the journal <id>` and a line end
- **AND** a stream from sequence 1 gives the 5 events
- **AND** each event has the id, the world, the text and the time of its line in the backup
- **AND** after a restart of the server on `<dir>/new.db`, the start passes the check of the chain

#### Scenario: A backup of the restored journal has the version 3
- **GIVEN** a server restored the version 1 backup `<dir>/b1.jsonl`
- **WHEN** the user runs `mu journal backup <dir>/b2.jsonl`
- **THEN** the header of `<dir>/b2.jsonl` has `version` 3, and each event line has a `world_key`
- **AND** the two event lines of `alpha/aria` have the same `world_key`

#### Scenario: A changed text in a version 1 backup
- **GIVEN** a version 1 backup of events 1 to 5 in which the user changed the text of event 3
- **WHEN** the user runs `mu journal restore` with it on a server that waits for a restore
- **THEN** stderr names line 4, the exit status is 1, and the server still waits for a restore with an empty journal

### Requirement: A restore reads a version 2 backup
`mu journal restore` SHALL read a backup whose header has `version` 2. The server SHALL check each line of it against the hash chain of the journal format 4. It SHALL then write a journal of the current format with the world ids of the backup, and it SHALL turn the streams into metadata as the move of a file of the format 4 does. IF a line does not check, THEN the server SHALL refuse the backup, as for the version 3.

#### Scenario: A restore of a version 2 backup
- **GIVEN** a version 2 backup `<dir>/b2.jsonl` of a journal with the journal id `<id>`, in which event 1 is the line `Bob waves.` of `alpha/aria` with the stream `old`, and event 2 is a line of `alpha/aria` with the stream `__player_names`
- **AND** a server with `--journal-file <dir>/new.db --wait-for-restore`
- **WHEN** the user runs `mu journal restore <dir>/b2.jsonl` on its socket, and a client reads the stream from sequence 1
- **THEN** stdout is `<dir>/b2.jsonl: 2 events restored to the journal <id>` and a line end
- **AND** event 1 has the one stream `main`, and event 2 has the one stream `__player_names`
- **AND** after a restart of the server on `<dir>/new.db`, the start passes the check of the chain

#### Scenario: A changed stream in a version 2 backup
- **GIVEN** a version 2 backup of events 1 to 5 in which the user changed the stream of event 3
- **WHEN** the user runs `mu journal restore` with it on a server that waits for a restore
- **THEN** stderr names line 4, the exit status is 1, and the server still waits for a restore with an empty journal
