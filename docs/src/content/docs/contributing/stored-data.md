---
title: Stored data and safety
description: Who writes the stored data of mu, what never goes into a file, and the migration of an older format.
sidebar:
  order: 9
---

This page states the rules for the data that mu keeps between two runs. Stored data is the event journal, the configuration files, and the secret items that the server makes.

## Who writes stored data

In mu, only the server writes the configuration files and the secret items. A client and a verb ask the server through the API, and the server writes. A person can still edit a configuration file by hand. The decision [Configuration ownership](/decisions/configuration-ownership/) gives the reason.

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

### How a migration runs

The project plans this part, and mu does not do it yet. `mu doctor` finds the migration state of each kind of stored data. In its fix mode, it runs the migrations that are not done. The migrations also get a verb or verbs of their own, so a player can run them with no `doctor`. The names of these verbs and of the fix mode are still open.
