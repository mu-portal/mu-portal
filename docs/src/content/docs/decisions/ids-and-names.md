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

- The journal holds the id of each world beside its name. A rename of a world changes its name, and the id stays.
- A configuration file keeps the name of a world. When the server loads the file, it finds the id for the name. The settings files of a device and of a surface are the only ones whose path holds an id.
- The sentences of a plan keep the name of a block.
- The part [The identity of a surface](/decisions/surfaces/#the-identity-of-a-surface) of the decision Surfaces states the id of a surface.

Today the journal, each event, each start of the server, each world, each device and each surface have an id.

### The id of a world

The ids of a world, a device and a surface are built. The id of a block is not built yet.

- A world gets its id from the journal when the server loads it: at the start, at a reload and at an add. The journal finds the id for the name. For a name that it does not hold, it makes a new ULID and stores it. So a world has its id before its first event. A journal in memory does the same, and it keeps the ids for its run only.
- The id never changes. It stays across a restart of the server and across a rename. A world that the user removes and then adds again with the same name gets the id of before.
- The server lists a world only with an id. If the journal cannot store the id at the start, the server does not start. If it cannot at a later load, the server does not list the world, and the next reload tries again.
- Each answer of the API that names a world holds the id beside the name: a world of the list, an event, a change of a world, a record and a read position of the presence, and an event of a backup. The part [The id in a request](#the-id-in-a-request) says what a request holds.
- A person reads the id with `mu world list --json`, and in the lines of a backup file.
- A restore of a backup gives each world the id that the backup holds for its name. A loaded world that the backup does not hold, such as a world that recorded no event, gets a new id. A restore is the one case where a running server reads a new id for a name. The journal of before the restore is gone then, and the server tells each client to read the list again.
- If the journal cannot store an id after a restore, the restore fails and names the world. The server then connects no world, so no event gets an id that the journal does not hold. A script that loads before the server starts again can still read the old id.
- The presence file names a world by its id. The decision [Presence](/decisions/presence/) says what that means for a rename.

### The id of a device

- The server gives a device its id, and the device file holds it beside the name. A paired device gets it at the pairing. The host gets it when a client first runs on it, or when a verb first writes its settings.
- The id never changes. It stays across a rename, across a restart of the server, and when the device pairs again with the same key. After a revoke, a new pairing gives a new id.
- No request says which device its caller is, because the server knows it from the connection. A call that acts on one device holds the id of that device. The verb reads the list of the devices, finds the device with the name that the person typed, and sends its id. Only `mu config show --device` and `mu device get` send the name for the configuration, and the server finds the id for it. No two devices have the same name at one time.
- The presence file and the path of the settings, `clients/devices/<id>.toml`, name a device by its id. So a rename changes only the device file.
- The settings file is a configuration file with an id and no name in its path. With the name, each rename must move the file, and a copy of the name must stay in step with the device file. `mu device edit <name>` opens the file, so a person does not need the id.
- A person reads the id with `mu device list --json` and `mu device show --json`.

### The id of a surface

- The server gives a surface its id when a client first runs it. The device file holds the id beside the name and the id of the device.
- The id never changes. It stays across a rename, a restart of the server and a new start of the client. A surface that is made again after a remove gets a new id.
- A request that acts on a surface holds the id of its device and the id of the surface. The device of a call that changes a layout or reports the presence comes from the connection, so such a call holds only the id of the surface. A device cannot name a surface of another device in it.
- The presence file and the path of the settings, `clients/surfaces/<device id>/<surface id>.toml`, name a surface by the two ids. So a rename changes only the device file.
- Two devices can each have a surface with the same name. A person types `<device>#<surface>` for a surface of another device. No name of a device or of a surface holds a `#`, so the text has one meaning.
- A client sends the name with its first call, because it does not know the id yet. The answer holds the id.
- A person reads the id with `mu surface list --json` and `mu surface show --json`.

### The id in a request

- Each request that names a world that exists holds the id of that world, and not its name. These are a send, a typed text, a connect, a disconnect, a refresh of the player names, a remove, a rename, a new password, a read of the password status, a search of one world, and a report of the presence.
- A request holds a name where a person gives one. The new name of a rename and the name of a new world are names. The key of a layout entry and a pattern of worlds also stay names, because they come from a configuration file.
- A person types a name, and no command takes an id. A verb such as `mu world remove` reads the list of the worlds, finds the world with exactly the typed name, and sends its id. If the list holds no world of that name, the verb makes no other call and says so.
- A client keeps each state of a world by its id, and it shows the name. After a rename, the list holds the same id with a new name. The client then shows the new name, and the world keeps its tab, its layout, its editor and its scroll place.
- After a restore of a backup, a name can have another id. The client then moves the state of the world of that name to the new id. So a world with the same name stays the same world on the screen.
- If the server lists no world for the id of a request, the call fails with `not_found`. The error names the world by the name that the journal holds for the id. If the journal holds none, the error holds the id.
- A report of the presence is the exception. The server ignores an id that it does not list, and the call stays open, as the decision [Presence](/decisions/presence/#a-world-in-the-presence) says.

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

The Lua table `mu.world` also holds the key `id`. It holds the id of the world. It held the name before the id of a world was built, so a script that read `id` for the name now reads `name`. In a verb that asks no server, such as `mu world input`, the key holds 26 zeros, because only the journal of a server gives the id.

No field of a log or of a span says `id` for a name. There, the field `mu.world.name` holds the name of a world, and the field `mu.world.id` holds its id.

## Reason

- One word has one meaning. A person expects an id to stay, but `mu world rename` and `block-rename` change what mu called an id.
- A rename must not move stored data. The journal shows the way: it holds an id that never changes and a name beside it. So a rename of a world changes one name and no event.
- A person reads and types names. An id of 26 characters helps a program, and it is noise on a screen.

## Alternatives

- A UUID as the form of an id. Each id that mu stores is a ULID today. A ULID sorts by its time, and the journal depends on that.
- Show the id beside the name in each list. A person seldom needs it, and each list grows by one long column.
- Let a command take an id as well as a name. Then each argument needs a rule for a text that can be both, and a script of a person holds ids that nobody can read.

## Consequences

- The help, the notices and the errors of mu say "name" for the name of a world, of a block, of a line rule and of a script.
- The usage line of a verb shows what the argument names, such as `<WORLD>` or `<BLOCK>`.
- The code and each key that a program reads say `name` for a name, and `id` only for an id. The Lua key `mu.world.id` and the telemetry field `mu.world.id` hold the id of a world.
- Each later thing with an id uses the form of this page.
