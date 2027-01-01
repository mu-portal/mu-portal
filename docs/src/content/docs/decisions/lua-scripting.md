---
title: Luau scripting
description: Scripts use Luau, a dialect of Lua, for configuration and for behavior, with limits on each script.
sidebar:
  order: 8
---

## Decision

Scripts use Luau, a dialect of Lua that comes from Lua 5.1. Each script runs with limits, and a script of the owner has them too. A script gets only the libraries `string`, `table`, `math` and `utf8`. It has no file access, no process access and no bytecode. It loads only the built-in modules of the binary. It has a memory limit, a step limit and a time check. It reaches the server only through the table `mu`, which holds the log, the clock and the values of its world.

Simple triggers and highlights do not need a script. A rule in TOML states them. Each rule that matches a line applies, and a rule with `stop = true` ends the check of the line. The guide [The configuration](/guides/configuration/#line-rules) describes the rules.

Scripts run on the server and never block a client.

### Two uses of Lua

| | Configuration Lua | Behavior Lua |
|---|---|---|
| Runs | Once, at the load or the reload of a world | On each event and each input |
| Does | Returns a table of fields | Registers triggers, macros, hooks and handlers |
| Effect | One more layer of the [world configuration](/decisions/world-type-profiles/) | Acts through commands |
| Limits | Pure: no I/O, no time, no random numbers, no network | The limits above |

Every layer, from global to character, can have a TOML file, a Lua file or both. Configuration Lua can read the values of its parent layer.

### Hooks and handlers

The page [The path of a line](/decisions/path-of-a-line/) states the four jobs on a line: input, record, view and reaction. A hook does the input job, and a handler does the reaction job.

A hook runs on a line from the player, before the game gets it. It can pass, replace, drop or refuse the line. A refusal has a text, which each client shows with the refused line. No hook runs on a line from the game, because the journal holds that line as the game sent it. A script that hides or rewrites a line from the game takes part in the view, and it is planned. A hook must finish within a small budget, because the session waits for it. A hook that ends with an error holds its line. A hook that passes the step limit or the memory limit holds its line too, and goes off until the world connects again. A hook that takes too long also goes off.

A handler runs after the event is in the journal. It cannot change the event. It returns commands, for example send a line, echo, notify, emit a custom event, set a variable or start a timer.

A script never does I/O inside a session. It returns commands, and the server checks and runs them. The result of each command is a new event in the journal.

### Events and calls

Scripts see the same events that the journal records. These are connect, disconnect, a line, a prompt, a sent input, GMCP and MSDP data, a timer, a custom event and a script error. Each event has a source: the game, the player, a script, the system or a credential.

A Lua call starts from one of these sources:

- an event
- a timer
- a client command that matches a macro
- the API call `Invoke`, from a client or from an agent
- a custom event that another script emits

### Lua states

Each world has one Lua state. It runs inside the session of that world, so a world handles its events one at a time, in sequence order. A script for one character cannot touch the state of another world. A slow script stalls only its own world.

The global layer can also define server scripts. They run once, in one state of the server, and they see the events of every world. They can send to any world.

A command from a handler makes later events. It does not call the handler again at once. A limit on the depth of custom events stops a loop.

A script error is an event that names the file and the line. It does not stop the session.

### A reload

A reload applies a changed script to an open session. The server loads the scripts of the world into a new state. If each script loads, the session uses the new state from its next line on, and the connection stays open. If one script does not load, the session keeps the old state with each script as it was. At the start of the server, a script that does not load is left out, and the other scripts run.

The server also watches `scripts/`, so a saved script needs no reload. The watcher starts only if no other user can write the configuration directory or its `scripts/`. After a file had no change for 300 ms, the server makes a pass. A pass makes the swap of a reload for each world whose scripts changed, and changes nothing else. A TOML file still needs `mu config reload`. Each swap records the system line `scripts changed, applied` in the journal of the world. The flag `--script-watch off` turns the watcher off.

### Trust

- A shared plugin cannot set the host, the port, TLS, a credential or a field of the table `anti_idle` of a world. It can read the login name.
- No Lua state ever holds a password, trusted or not. The session fills the login template itself. A script that starts a login sends a `login` command, and the server adds the credentials.
- The journal records the login line with the password replaced by `****`.
- A script can send to its own world. A send to another world needs a trusted layer of the owner, never a shared plugin.

The runtime is the `mlua` crate, which builds Luau from source, so the host needs no Lua library.

## Reason

Lua is the scripting language that MU* players already know from MUSHclient. MUSHclient scripts are Lua 5.1, and Luau comes from Lua 5.1, so those habits stay.

Luau is made for scripts that the host does not trust. The host can stop a script at each turn of a loop, at each function call and at each step of a pattern match. Luau has no method that runs when the collector frees an object, so no code of a script runs out of the reach of the host. Stock Lua cannot stop a script inside a pattern match, and one slow pattern blocks its world.

Each script has the limits because the session waits for a hook. A loop in a script of the owner stalls a world as a loop in a plugin does. A script that reads a file or the environment can send a secret to a game. One rule for each script also leaves no trusted path that a plugin can get into.

A script changes often while its owner writes it, so a reload applies it with no reconnect. The old state stays after a failed load, because a session with one script less sends lines to the game in the wrong form.

A script loads only the modules that the binary holds, because the scripts of the built-in types share one parser. A module from the configuration directory needs its own decision first. Each script gets its own copy of a module, so no script changes the module of another script.

Configuration Lua runs once and returns data, so each value of a world still comes from one file. Behavior Lua acts only through commands, so a test can feed events in and check the commands that come out. One state for each world keeps the worlds apart. A password that never enters Lua cannot leak from a script.

## Source

The first exploration. The OpenSpec change `project-foundation` recorded it. The Phase 1 exploration added the two uses, the hooks, the events and the trust rules. The OpenSpec change `lua-input-hooks` added the limits on each script, the refusal and the swap at a reload. It also moved the scripts from stock Lua to Luau. The OpenSpec change `lua-script-watcher` added the watcher of the scripts and the system line of a swap.
