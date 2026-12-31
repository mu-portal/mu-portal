---
title: World-type profiles
description: A world inherits its configuration through layers, from global defaults to one character.
sidebar:
  order: 9
---

## Decision

A world is one character on one game. A game is one server, for example one TinyMUX game. One game can have several characters.

Each world has a type, for example TinyMUX, AresMUSH or Evennia. A profile for each type holds the differences between the servers. Examples are the login command, the anti-idle command, the text encoding and the supported telnet options.

The configuration of a world comes from five layers. Each layer names its parent with `extends`.

| Layer | Holds | Example |
|---|---|---|
| Global | The defaults of the owner for every world | `columns = 100` |
| Built-in type | The quirks of one server family. It ships inside the binary. | TinyMUX reads `%r` as a line break |
| User type | Defaults that several games share | a set of roleplay highlights |
| Game | One server | the host, the port and TLS |
| Character | One login | the login name and a reference to the password |

The layers merge in this order, from global to character:

- A field, for example the window width `columns`, takes its value from the last layer that sets it.
- The scene commands, the list `ic.commands`, add up. Each layer adds its items to the ones before it, and no layer removes one.
- Rules, macros and scripts accumulate. Each layer adds to the ones before it. A layer removes an inherited entry with the table `disable`, which has one list of names for the rules and one for the scripts. A rule and a script can have the same name.

The line rules run in another order: the character, the game, the user types, the global file and then the built-in types. So the rule that is nearest to the character is first, and a rule of yours is always before a rule that ships with mu. The rules of one file run in the order of the file.

A built-in type holds line rules for the pages, the channel lines and the connect notices of its server. They are on by default. Most MUD clients turn no trigger on by default. Each one keeps the line in `main`, so a layout with no output for another stream shows the line as before. It only adds a stream, or says that the line is no [IC line](/guides/configuration/#ic-lines). A layer turns such a rule off with `disable.rules`, or replaces it with a rule of the same name.

Of the fields, a built-in type sets only quirk fields. Examples are the encoding, the telnet options, the login, the anti-idle command, the pattern of the quit command, the names of players and the scene commands. It does not set a preference such as `columns`. Thus a global default reaches every world, but a global default cannot override a quirk of a type by accident.

A built-in type can also hold Lua scripts, inside the binary. A world gets the scripts of each built-in type of its chain, as it gets the scripts of a user type. A layer removes such a script with `disable.scripts`, or replaces it with a script of the same name. The global file inherits nothing, so its table `disable` removes the entries of the built-in types, for all worlds.

The files are TOML. The `figment2` crate merges the fields of the layers and records which file set each value. `figment2` is a fork of `figment` with the same API. The project uses the fork because `figment` has had no release for a long time and depends on an old `toml` crate. The rules and the scripts stay out of the merge. A merge joins the fields of two tables, but a rule replaces the whole inherited rule of the same name. A loop in the `extends` chain is an error.

A password is never a value in a file. A character names a secret, and the server reads it through its secret store. A layer from a shared plugin cannot set the host, the port, TLS, the login name, the secret, the login template or a field of the table `anti_idle`.

A later layer source can be Lua. It returns a table of fields, and the same merge rules apply to it. The [Lua decision](/decisions/lua-scripting/) describes it.

## Reason

The game servers differ in small ways that break a client that treats them alike. The telnet spike found examples. TinyMUX takes a GMCP message from the client before the login as a failed connect. AresMUSH asks for `utf-8` in lowercase. Evennia starts compression in the middle of a read. A profile puts those differences in data and keeps them out of the connection code. A new server type then needs a new profile and no new code path.

Each server also writes a page, a whisper and a channel line in its own format. So the type holds the commands that take a list of players. It also holds the patterns that find the sender of a page, and the line rules for pages and channels. A pattern is a regex, as in a line rule, because one server has several formats.

The commands that talk, pose or emit in a room differ too. mu needs them to tell a pose from the answer to a command, so the type holds them as its scene commands. A game often adds one pose command of its own. With a list that replaces the list of the type, the player must copy the whole list, and a later version of the type cannot add to it. So the lists add up. A command too many only lets the answer to that command count as an IC line, so mu has no way to remove one.

The owner plays several characters on one server. Without a character layer, each character repeats the whole game configuration.

TOML with `extends` covers the inheritance with no new language. Pkl gives typed inheritance, but it needs an external `pkl` program on each server host, and the product ships as one binary. A new DSL is a second language to learn and keep. Code generation fixes the types at build time, so a player cannot add one.

## Source

The first exploration. The OpenSpec change `project-foundation` recorded it. The Phase 1 exploration added the layers.
