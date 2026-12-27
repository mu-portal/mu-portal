---
title: Ids and names
description: An id comes from mu and never changes. A name comes from a person, and the person can change it.
sidebar:
  order: 44
---

## Decision

mu gives a thing an id, and a person gives a thing a name. The two are different, and mu uses one word for each. This page records the decision, and not what is built. The [glossary](/glossary/#id) holds the two terms.

### The rule

- An id comes from the system. No person chooses it, and it never changes.
- A name comes from a person. The person can change it, and the thing stays the same thing.
- A thing that a person can rename has both. Stored data holds the id, and a person reads and types the name.
- In each help text, each notice and each error, mu says "name" for a name. It says "id" only for an id.

### The names

Four things have a name that mu called an id before this decision:

- a world, such as `alpha/aria`. The name of its game and the name of its character are the two parts.
- a block of a layout, such as `main`
- a line rule
- a script

A stream, a layout, a world type and a device had a name before.

### The things that get an id

A world, a device, a block and a surface each get an id. A line rule and a script get no id.

- The journal holds a key for each world, and that key is the id of the world. A rename of a world changes its name, and the key stays.
- A configuration file keeps the name. When the server loads the file, it finds the id for the name.
- The sentences of a plan keep the name of a block.
- The part [The identity of a surface](/decisions/surfaces/#the-identity-of-a-surface) of the decision Surfaces states the id of a surface.

Today the journal, each event and each start of the server have an id.

### The form of an id

- An id that mu stores is a ULID. A ULID holds a time and a random part.
- mu writes an id as 26 characters in upper case, such as `01JG3ZK0A1B2C3D4E5F6G7H8J9`. An id starts with a digit, and the name of a world and the name of a block each start with a letter. So for these two, a text is never both a name and an id. The name of a device can hold only digits, so a text of 26 digits can have the form of both. No command takes an id, so mu reads such a text as a name.
- The short form of an id is its last 8 characters, such as `F6G7H8J9`. They are a part of the random part.
- A person sees an id only on request. mu shows a name in each other place. Machine output and a backup file hold an id, and no command takes an id.
- A thing with no name, such as a surface that the person gave none, shows the short form of its id.

### The code and the keys that a program reads

The code and each key that a program reads say `name` for a name:

- the types, the fields and the comments of the code
- the fields of the API
- the keys of each `--json` output. The output of `mu layout block-list --json` holds the kind of a block under `kind`
- the key `name` of a script in the TOML that `mu world show` prints
- the key `name` of the Lua table `mu.world`

One old key stays. The Lua table `mu.world` also holds the key `id`, with the same text as `name`, so a script that reads `id` keeps working. A later version changes or removes that key.

No field of a log or of a span says `id` for a name. There, the field `mu.world` holds the name of a world.

## Reason

- One word has one meaning. A person expects an id to stay, but `mu world rename` and `block-rename` change what mu called an id.
- A rename must not move stored data. The journal shows the way: it holds a key that never changes and a name beside it, so a rename of a world changes one name and no event.
- A person reads and types names. An id of 26 characters helps a program, and it is noise on a screen.

## Alternatives

- A UUID as the form of an id. Each id that mu stores is a ULID today. A ULID sorts by its time, and the journal depends on that.
- Show the id beside the name in each list. A person seldom needs it, and each list grows by one long column.
- Let a command take an id as well as a name. Then each argument needs a rule for a text that can be both, and a script of a person holds ids that nobody can read.

## Consequences

- The help, the notices and the errors of mu say "name" for the name of a world, of a block, of a line rule and of a script.
- The usage line of a verb shows what the argument names, such as `<WORLD>` or `<BLOCK>`.
- The code and each key that a program reads say `name` for a name. The Lua key `mu.world.id` is the one old key.
- Each later thing with an id uses the form of this page.
