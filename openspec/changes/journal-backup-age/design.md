# Design

## Context

See proposal.md for the reasons. `crates/mu-cli/src/journal_verb.rs` owns both verbs. `write_backup` writes each JSON line through a `BufWriter` to a `tempfile::NamedTempFile` in the directory of `<file>`, with the mode 0600. It calls `persist_noclobber` after the last event. `restore` reads the file line by line on a blocking thread and sends each event through the client-streaming call `RestoreJournal`. A line that the verb cannot read ends the stream with a message that holds no event, and the server then refuses the whole restore. `crates/mu-cli/src/backup_format.rs` owns the JSON Lines. `crates/mu-cli/src/password.rs` owns the prompt.

The author read the source and the change log of the crate `age` 0.13.0, and the current documentation of the `age` tool. A trial outside the repository used the crate and the `age` tool 1.4.0. Each one opened a file of the other for a post-quantum key. The trial also showed the error of the crate for each kind of damage, which D7 uses.

## Goals / Non-Goals

**Goals:**

- All encryption is in the verb. The server, the API and the journal file know nothing of it.
- One code path writes the lines and one reads them, for a plain and for an encrypted backup.

**Non-Goals:**

- A claim that `mu` implements the age format. The crate `age` implements it, and this change has no test for a clause of the format.
- Wiping each copy of a plain line from memory.

## Decisions

### D1: The crate `age` does the encryption

`age` is the Rust library of the age format, by the author of the tool `rage`. Its license is MIT or Apache-2.0, and its last release is from December 2026. It enters `[workspace.dependencies]` with `default-features = false` and the feature `armor`. The default features hold only the classic keys, which D2 leaves out. The feature `armor` adds no crate. The change does not use the feature `cli-common`, because it brings `pinentry`, `console` and a second prompt.

`cargo deny check` with the crate in a copy of this workspace gives these results:

- Licenses, sources and bans pass. The list of licenses does not change.
- Four crates give a new warning about two copies: `nom`, `thiserror`, `thiserror-impl` and `toml`. The tree has both copies of `thiserror` today, through other crates. Each older copy gets an entry in `skip`. Its reason names each crate that pulls it, as `cargo tree -i` lists them.
- The advisory RUSTSEC-2026-0374 fails: `basic-toml` is unmaintained. `i18n-config` uses it, and only two macro crates of the translation of `age` use `i18n-config`. So it runs at the build and is not in the binary. `deny.toml` gets an `ignore` entry with this reason, as it has for `astral-tokio-tar`.

Alternative: run the program `age`. Rejected, because the player must install it, and the verb then depends on its version and its messages. Alternative: the crates of the ciphers with a file layout of our own. Rejected by the task and by the rule to reuse open source.

### D2: One kind of key for each backup, and only post-quantum public keys

`--recipient` and `--recipients-file` build a list of `age::pq::Recipient`. `--passphrase` conflicts with both in clap. The format allows a passphrase only as the one recipient of a file. The long names are the names of the `age` tool.

The crate marks `x25519::Recipient` as deprecated and plans to turn its feature off by default. The current `age-keygen` makes post-quantum keys. A backup has a long life in places that others can read, so the change starts with the stronger kind only. A later change can add the classic keys with the feature `legacy`, and no file changes.

Alternative: accept classic keys too. This needs an `expect` of the lint `deprecated`. It also adds a refusal of a classic and a post-quantum key together, because the crate forbids the mix.

### D3: A new module holds each use of the crate

`crates/mu-cli/src/backup_age.rs` is the only file of `src` that calls the functions of `age`. `journal_verb.rs` names only its types for the writer. The module has two halves:

- For a backup, it reads the key options and gives an `age::Encryptor`.
- For a restore, it reads the start of a file and gives its kind: plain, for identities or with a passphrase. It then opens an encrypted file with the identities or the passphrase, and gives a reader of the plain lines.

Each half is a set of functions and concrete types. There is no trait, because no seam has two implementations.

### D4: The lines go through the encryption before they reach the file

`write_backup` gets an `Option<age::Encryptor>`. The whole backup is one age stream, and not one for each line. `write_backup` writes to an enum with two variants: the `BufWriter` of today, or an `age::stream::StreamWriter` around that `BufWriter`. The enum implements `Write`, and its `finish` gives the temporary file back. For the encrypted variant, `finish` first writes the last part of the age file. The rest of `write_backup` stays: the temporary file in the same directory, the mode 0600, the sync and `persist_noclobber`.

The `StreamWriter` keeps at most 64 KiB of plain text in memory, and writes a part only after its encryption. So the temporary file never holds plain text, and the verb never holds the journal. A backup that fails drops the temporary file, as today.

Alternative: write the plain file, then encrypt it. Rejected, because the plain text reaches the disk. Alternative: a JSON Lines file whose lines are each encrypted. Rejected, because this is a file format of our own. It also shows the count and the length of the events, and repeats the key data on each line.

### D5: A restore reads the kind of the file from its start

The verb reads as many bytes as the longer of the two marks: `age-encryption.org/` for the binary form and `-----BEGIN AGE ENCRYPTED FILE-----` for the text form. It puts those bytes before the rest of the file again with `Read::chain`, so the file can be a pipe. Each other start is a plain backup, whose reader gives the error of today for a file that is no backup.

The mark has no version number. So an age file of a later version of the format gives the third row of D7, and not an error about JSON.

### D6: Each secret comes from a file or a prompt, and as late as possible

A backup takes these steps before it calls the server: it refuses a `<file>` that exists, reads the keys or asks for the passphrase, and builds the `Encryptor`. So a bad key starts no server, and a stream never waits for a person.

A restore opens the file and reads its kind. It refuses a kind that does not fit `--identity`, and reads the identity files. Then it makes sure that a server answers. Only then it asks for the passphrase, opens the backup and reads the header line. So the check of the server moves before the read of the header, for a plain backup too.

`password::ask` asks two times and stays as it is for the backup. The restore gets a new function `ask_once` beside it, which shares the prompt, the read of stdin and the errors. The answers go into `age::secrecy::SecretString`. The identity files go through `age::IdentityFile::from_buffer`, whose error names a line number and not the line.

Alternative: an environment variable, as some backup tools have. Rejected, because each child process inherits it and other programs of the user can read it. Alternative: an option for a file descriptor. Rejected, because a path under `/dev/fd` already does this on Linux and macOS.

### D7: Each failure of the crate gets a text of mu

| What the crate reports | What the player sees |
|---|---|
| `NoMatchingKeys` | `no identity opens the backup, or the backup is damaged` |
| `DecryptionFailed` at the open, with a passphrase | `the passphrase is wrong or the backup is damaged` |
| `UnknownFormat` | `the backup is damaged, or a later version of age made it` |
| `ExcessiveWork` | `the passphrase of the backup has the work factor <n>, and mu accepts at most 22` |
| `InvalidData` or `UnexpectedEof` in a read of the file | `the backup is damaged or ends early` |
| Each other error of a read | The error of the system, so a fault of the disk does not look like damage |
| Each other error at the open | `the backup is damaged or ends early` |

A damaged key part of the header gives `NoMatchingKeys`, so the first row names both causes. The crate gives `UnknownFormat` also for a header that does not parse, so the third row names both causes too. The text of the crate only tells the player to upgrade. For `ExcessiveWork`, the crate computes a duration with a shift that can overflow, so `mu` writes its own text. A small reader around the `StreamReader` gives the text for damage in the lines. The error then takes the path of a line that does not read, which is there today: the verb sends a message with no event, and the server refuses the restore. This holds also for damage after the last event line, because the verb ends the stream only after the reader comes to the end of the file with no error.

The error of a bad `--recipient` names the option, and never the text. So the verb parses the key itself, and not through a clap `value_parser`, because clap shows the bad value. A player can also give a secret key, or the whole text of a key file, in the place of the path of `--recipients-file` or `--identity`. If the path holds a text with the shape of a secret key at any place, each error names only the option and not the path. The shape is `AGE-SECRET-KEY-`, then `PQ-` or nothing, then `1` and at least 32 letters or digits, with no regard to the case of the letters. So a file with a name such as `age-secret-key-mu.txt` opens, and its errors name it.

### D8: The lines, the version and the migration stay as they are

The age file holds the same version 2 lines. The version of the header names the fields of the lines, and these do not change. So the change adds no schema file. The restore reads versions 1 and 2 in an age file, because the decryption comes before the read of the header.

The rule for migrations covers stored data: the journal, the configuration files and the secret items. A backup is an export that the player keeps, and this change touches none of the three. So there is no migration, no migration library, no copy of the journal and no test with an old journal. A plain backup of an older build restores as before. An older `mu` cannot restore an encrypted backup. It fails at the first line and changes nothing.

The page for stored data gets one part that says this about a backup, with one duty: a restore goes on reading each kind of backup that a release wrote.

### D9: The change needs no span and no metric

The encrypted file is a new form of an exit point that exists, the file of the backup verb. The verb is a client process, and only the server exports telemetry. The calls `BackupJournal` and `RestoreJournal` have their spans on the server, and these do not change. The server does not learn that a backup is encrypted.

### D10: The cost of a passphrase is the same on each machine

By default, the crate picks the work factor of a passphrase from the speed of the machine, and the restore refuses a file that costs much more than its own machine would pick. So a slow machine can refuse the backup of a fast one. The change sets both numbers itself. A backup uses the work factor 18, and a restore accepts at most 22. Both are the defaults of the `age` tool. The factor 18 needs 256 MiB of memory, and the factor 22 needs 4 GiB. On the machine of the author it takes less than one second.

In a debug build with no optimization, the factor 18 takes 20 seconds. `Cargo.toml` gets `opt-level = 3` for the crates `scrypt` and `salsa20` in the profile `dev`, as it has for `mlua`. The same step then takes less than one second, so the tests stay fast.

## What enforces each rule

| Rule | Enforced by |
|---|---|
| The dependency policy | `cargo deny check` in `mise run check` |
| The crates of `mu-cli` | `crates/mu-cli/tests/workspace_boundary.rs` |
| Only `backup_age.rs` calls the crate (D3) | Review alone |
| No option takes a secret (D6) | Review alone |
| The two work factors (D10) | Review alone. They are two constants, and a test of them tests the crate |
| The scenarios of the delta spec | The tests that tasks.md names |

## Risks / Trade-offs

- [The authors of `age` call each release before 1.0 a beta] → The format is stable and public, so the `age` tool opens each backup with no `mu`. The guide shows how.
- [A lost key or passphrase makes a backup useless] → The guide says to keep the key away from the backup, and to try a restore.
- [A weak passphrase can be guessed from a copied file] → The guide recommends a key, and a long passphrase where a key does not fit.
- [A new release of the crate drops a kind of key] → The tests restore a backup of each kind that `mu` writes.
- [`mu` gets about 70 more crates] → `cargo deny` checks each one.

## Migration Plan

None. D8 gives the reason. A player who goes back to an older `mu` can decrypt a backup with the `age` tool and restore the plain lines.

## Requirement map

| Requirement | Decision |
|---|---|
| mu journal backup writes the journal to a file | D8 |
| An encrypted backup is an age file with the lines of a plain backup | D1, D4, D6, D8 |
| A backup can be encrypted to public keys | D2, D3 |
| A backup can be encrypted with a passphrase | D2, D6 |
| The plain text of an encrypted backup never reaches the disk | D4 |
| A backup refuses a key that it cannot use | D2, D6, D7 |
| A restore detects an encrypted backup | D5, D8 |
| A restore reads the secret key from a file | D3, D6 |
| A restore asks for the passphrase of a backup | D6, D10 |
| A restore says why it cannot open a backup | D6, D7 |
| A restore refuses a damaged encrypted backup | D7 |

## Reuse

- The crate `age` enters `Cargo.toml` and `crates/mu-cli/Cargo.toml`, and the allowed crates in `crates/mu-cli/tests/workspace_boundary.rs`, as the crate `jsonschema` did.
- The exceptions follow the entries of `deny.toml`.
- The module `crates/mu-cli/src/backup_age.rs` (new) stands beside `crates/mu-cli/src/backup_format.rs`, which holds the lines in the same way.
- The writer and the reader stay in `crates/mu-cli/src/journal_verb.rs`.
- The prompt for one answer goes into `crates/mu-cli/src/password.rs`, beside `ask`.
- The tests on a terminal use `PtyVerb` of `crates/mu-cli/tests/support/process.rs`, as `crates/mu-cli/tests/world_edit.rs` does.
- The other tests go into `crates/mu-cli/tests/journal_backup.rs`, with its helpers for a server, a backup, a restore and the version 1 lines.

## Invariants

- I1: No file that an encrypted backup writes holds plain text at any time. Enforced: `crates/mu-cli/src/journal_verb.rs`. Test: `an_encrypted_backup_writes_only_age_data` in `crates/mu-cli/src/journal_verb.rs`.
- I2: A failed encrypted backup leaves no file. Enforced: `crates/mu-cli/src/journal_verb.rs`. Test: `a_failed_encrypted_stream_leaves_no_file` in `crates/mu-cli/src/journal_verb.rs`.
- I3: A backup that does not decrypt to its end changes no journal. Enforced: `crates/mu-cli/src/journal_verb.rs`. Test: `damage_after_good_lines` and `damage_after_the_last_event` in `crates/mu-cli/tests/journal_backup.rs`.
- I4: No error of `--recipient`, `--recipients-file` or `--identity` shows a secret key, or the text that the user gave as a key. Enforced: `crates/mu-cli/src/backup_age.rs`. Test: `a_secret_key_as_a_recipient_is_not_shown`, `a_secret_key_in_the_place_of_a_file_is_not_shown` and `a_bad_identity_file` in `crates/mu-cli/tests/journal_backup.rs`.

## Not covered

- Plain text in the memory of the verb, and in a swap file or a core dump of the system. The crate wipes its own buffers. The lines of `mu` and the messages of the API are normal memory.
- The journal file on the disk of the server, which stays plain text.
- The history of the shell: a secret key that a player types after `--recipient` is in it, although `mu` does not show the key.
- A secret key or a passphrase in another place of the command, such as `<file>`, an extra argument or `--passphrase=<text>`. The error of the file or of clap shows it. The guide and the help say that `--passphrase` takes no value.
- A plain file in the place of a backup with a passphrase. The restore reads it and asks for no passphrase. The guide says what that means.
- A restore with the backup itself on stdin and its passphrase on stdin. Both need the same stream. The player can run it on a terminal or give a file.
- An identity file that other users can read. `mu` gives no warning.
- An age file of another tool with a work factor above 22. The restore refuses it and names both numbers.
- Damage in the first bytes of an age file, the mark of D5. The restore then reads it as a plain backup and says that line 1 is bad. With `--identity`, it says that the backup is not encrypted or that its first bytes are damaged. The status is 1, and the journal does not change.
- A backup that a signal ends, such as Ctrl-C. The temporary file can stay in the directory, as for a plain backup. For an encrypted backup, it holds only age data.
- A passphrase with a line break. The prompt and stdin both end at the line.
- The same key two times. The backup then holds it two times and opens as usual.
