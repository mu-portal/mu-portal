# Spec Delta

## MODIFIED Requirements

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

## ADDED Requirements

### Requirement: An encrypted backup is an age file with the lines of a plain backup
WHERE the user gives `--recipient`, `--recipients-file` or `--passphrase`, `mu journal backup` SHALL write `<file>` as an age file in the binary form. The text inside it SHALL be the header line and the event lines of a plain backup. The mode of `<file>`, the line on stdout and the refusals SHALL be the same as for a plain backup.

#### Scenario: An encrypted backup of an empty journal
- **GIVEN** a server with `--journal-file <dir>/j.db` and no world, and a public key
- **WHEN** the user runs `mu journal backup <dir>/b.age --recipient <key>`
- **THEN** the exit status is 0, and the text that the secret key decrypts from `<dir>/b.age` is one header line with the `version` 2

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
