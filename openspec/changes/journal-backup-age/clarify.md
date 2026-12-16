# Clarify

The ask is the `goal` of `.openspec.yaml`, in the words of issue #586.

Each answer below is a proposal of the author. The owner did not confirm it yet, and decides at the plan review, before any code. The task also asked how the stream stays safe. That point has one sound answer, so the design states it as D4 and asks nothing.

## Questions

### Q1: Which keys does a backup use: a public key, a passphrase, or both?

**Answer:** Proposed by the author: both kinds, but one kind for each backup. A public key fits a backup that a script makes, because the machine then holds no secret. A passphrase fits a player with no key. The age format forbids the two in one file. A public key must be a post-quantum key, which the current `age-keygen` makes by default. The crate `age` marks the encryption to a classic key as deprecated and plans to turn it off. A backup can also lie in a cloud folder for years, so a key that a later quantum computer breaks is a poor choice for it.

### Q2: How does a restore get its key or its passphrase, with no secret on the command line or in the process list?

**Answer:** Proposed by the author: `--identity <file>` names the file with the secret key. A passphrase comes from a prompt on the terminal, or from one line of stdin when stdin is no terminal. A file descriptor needs no option of its own, because `--identity /dev/fd/3` and `--identity /dev/stdin` read one. There is no environment variable. A child process inherits it, and other programs of the same user can read it.

### Q3: Does a restore detect an encrypted file by itself?

**Answer:** Proposed by the author: yes. An age file starts with a fixed text, and a plain backup starts with `{`. A wrong key, a wrong passphrase and a damaged file each give an error with status 1, and the server keeps its empty journal and still waits.

### Q4: Is this a change to the format of stored data?

**Answer:** Proposed by the author: no, so it ships no migration. Stored data is what `mu` keeps between two runs: the journal, the configuration files and the secret items. A backup is an export that the player keeps. The journal file does not change. The lines inside the age file are the version 2 lines of today, so the version stays 2. A restore reads the versions 1 and 2, plain or encrypted.

### Q5: The crate `age` is a beta by its own words, and it brings the unmaintained crate `basic-toml`. Does the project take it?

**Answer:** Proposed by the author: yes, with one entry in `deny.toml`. `age` is the one maintained Rust library for the format, and its author also keeps the tool `rage`. `basic-toml` has no known vulnerability. Only macros of the translation crates use it at the build, so it is not in the `mu` binary. The other way is to run the `age` program, which the player must then install.
