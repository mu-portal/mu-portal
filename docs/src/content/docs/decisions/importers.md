---
title: Importers
description: BeipMU configuration first, TinyFugue files later.
sidebar:
  order: 11
---

## Decision

The first importer reads a BeipMU configuration and writes mu-portal worlds and rules. The configuration of the owner is the acceptance test. An importer for TinyFugue `.tfrc` files comes later.

`mu world import beipmu` reads the connections. The command reads the file, and the server writes each world through the same call as `mu world add`, so only the server writes a file or a secret. A password goes to the secret store, and no file holds it. A connect string that the importer cannot separate into a name and a password gives no login, and no part of it goes into a file.

Rules and triggers come later, from the same reading of the file. A BeipMU trigger maps to a line rule: its find string to `pattern`, its spawn window to `stream` with `until`, and its stop to `stop`. The other actions of a trigger have no line rule, and an alias has none, so the importer reports them.

The project does not build an evaluator for the TinyFugue macro language. An importer converts what it can and reports the rest.

## Reason

The owner plays with BeipMU today, so that importer makes the client usable for its first user. The TinyFugue macro language is large, and a faithful evaluator is a project by itself.

## Source

The first exploration. The OpenSpec change `project-foundation` recorded it.
