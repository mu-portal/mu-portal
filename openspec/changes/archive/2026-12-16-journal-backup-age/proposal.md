# Proposal

Tracked by issue #586. It builds on #580 (the journal backup).

## Why

A journal backup is plain JSON Lines text, and it holds what the player typed, such as a password sent to a game. The mode 0600 protects the file on one machine only. A copy on a shared disk, in a cloud folder or on another machine has no protection. A player who encrypts the file by hand leaves the plain file on the disk between the two steps.

## What Changes

- `mu journal backup` gets three options: `--recipient <key>`, `--recipients-file <file>` and `--passphrase`. With one of them, the backup is an age file. The verb encrypts each line before it writes it, so the plain text never reaches the disk.
- `mu journal restore` finds out by itself that a backup is an age file, and decrypts it as it sends it to the server.
- `mu journal restore` gets the option `--identity <file>`, the file with the secret key. For a backup with a passphrase, it asks for the passphrase.
- The guide for the backup, the decision page for the journal storage and the page for stored data tell about the encryption.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `journal-backup`: a backup can be an age file, and a restore reads one.

## Not in this change

- Encryption by default, and a setting that names the keys of each backup.
- Encryption of the journal file of the server. The journal on the disk of the server stays plain text.
- Keys that `mu` makes or keeps. The player makes a key with `age-keygen`.
- Classic age keys (`age1...` and `AGE-SECRET-KEY-1...`), SSH keys, and keys of age plugins, such as a hardware key.
- An identity file that has a passphrase of its own. The player can decrypt it with `age` and give it through a pipe.
- A signature. A public key does not prove who made a backup.
- An encrypted backup in the text form of age (armor). The backup writes the binary form. The restore reads both.
- A new version of the backup lines. The version stays 2.

## Choices that the owner will notice

- With no new option, a backup is plain text, as before. The name of the file changes nothing: `b.jsonl.age` with no option is a plain backup.
- A backup uses public keys or a passphrase, and never both. The age format does not allow both in one file. `--passphrase` with a key option is a usage error with status 2.
- `--recipient` and `--recipients-file` can each repeat, and can go together. Each key alone opens the backup.
- A key must be a post-quantum age key, `age1pq1...`. The current `age-keygen` makes this kind by default. A classic key fails with a message that names the kind that works. The key has about 2000 characters, so `--recipients-file` is the usual way to give it.
- No option takes a secret. If the text of `--recipient` is not a public key, the error does not show the text, because it can be a secret key.
- `--passphrase` takes no value. On a terminal the backup asks two times and shows nothing. With no terminal it reads one line of stdin. This is how `mu world add` and `mu secret set` ask. An empty passphrase fails. `mu` does not judge how strong a passphrase is.
- A restore asks for the passphrase one time, and only after a server answers. With no terminal it reads one line of stdin.
- No environment variable gives a key or a passphrase. Each process that the verb starts, such as a server, would inherit it.
- `--identity` can repeat. It reads any path, also `/dev/stdin` or `/dev/fd/3`, so a password manager can give the key with no file on the disk.
- `--identity` with a plain backup fails, and `--identity` with a passphrase backup fails. The option says that the player expects another file.
- A wrong key or passphrase and a damaged header of the file look the same to age. So the error names both causes.
- If the first bytes of an encrypted backup are damaged, the restore takes it for a plain backup and says that line 1 is bad.
- A passphrase has the scrypt work factor 18, and a restore accepts at most 22. Both are the defaults of the `age` tool. A backup or a restore with a passphrase uses 256 MiB of memory for a moment, less than one second on the machine of the author. This is how age makes a guess of the passphrase slow.
- If no server runs, a restore of a file with a bad header now reports the missing server first.
- `mu` gets the crate `age` and about 70 crates below it. Its authors call each release before 1.0 a beta. It also brings `basic-toml`, an unmaintained crate with no known vulnerability, which runs only at the build. `deny.toml` needs an exception for it.

## Differences from the convention of the field

- The options have the long names of the `age` tool. The `age` tool also takes classic keys, SSH keys and plugins. `mu` takes none of them.
- The `age` tool makes up a passphrase when the player gives an empty one. `mu` refuses an empty passphrase, as its other prompts do.

## Impact

- `crates/mu-cli`: the verb `mu journal`, a new module for the encryption, and the prompt.
- `Cargo.toml`, `Cargo.lock`, `deny.toml` and the list of allowed crates in `crates/mu-cli/tests/workspace_boundary.rs`: the crate `age`.
- `docs/`: the backup guide, the journal storage decision and the stored data page.
- No change to the API, the server, the journal file or the JSON Schema files.
