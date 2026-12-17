---
title: Stored data and safety
description: Who writes the stored data of mu, what never goes into a file, and the migration of an older format.
sidebar:
  order: 9
---

This page states the rules for the data that mu keeps between two runs. Stored data is the event journal, the configuration files, the secret items that the server makes, and the file of the pictures.

## Who writes stored data

In mu, only the server writes the configuration files, the secret items and the file of the pictures. A client and a verb ask the server through the API, and the server writes. A person can still edit a configuration file by hand. The decision [Configuration ownership](/decisions/configuration-ownership/) gives the reason.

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

A migration never changes the journal file in its place. The server checks the hash chain of the old file first. Then it writes the new journal to `<file>.new`, and checks the new chain. It keeps a copy of the old file as `<file>.format-<n>`, where `<n>` is the old format. Last, it renames `<file>.new` to the file. The decision [Journal storage](/decisions/journal-storage/) lists each step.

Two functions of the module `mu_core::journal::migrate` are the whole interface:

- `state` reads the header of a journal file with no lock and no write. Its answer is one of five states: missing, current, older, later or not a journal.
- `run` moves an older file to the current format. Its caller holds the lock of the file.

The project plans `mu doctor` and a migration verb, and mu does not have them yet. `mu doctor` will find the migration state with `state`. Its fix mode and the migration verb will call `run`. The names of these verbs and of the fix mode are still open.
