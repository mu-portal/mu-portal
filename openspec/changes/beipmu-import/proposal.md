# Proposal

## Why

A player who comes from BeipMU writes each world again by hand. Issue #547 tracks the change,
and it is one of the four checks of the Phase 2 acceptance (#548).

## What Changes

- A new command, `mu world import beipmu <FILE>`, reads a BeipMU configuration and adds one
  world for each character, through the server.
- The login of a world comes from the connect string of the character. A password goes to the
  secret store of the server, and no file holds it.
- The import takes the host, the port, TLS, the character set, the anti-idle line and the
  connect at start.
- For a TLS game whose certificate the roots reject, the import shows the fingerprint and asks
  before it pins it.
- `--dry-run` shows the plan. It reaches no server and writes nothing.
- The import reports what it does not take.
- The call `AddWorld` takes more optional fields, so that it can write these settings.

Choices that the owner notices in use:

| Choice | Value |
|---|---|
| Command | `mu world import beipmu <FILE>` |
| Flags | `--dry-run`, `--type <TYPE>`, `--server`, `--device` |
| Type of each new game | `tinymux`, or the value of `--type`. BeipMU stores no server type |
| World id | The server name and the character name, in lowercase. Each run of other characters is one `-`. An id that starts with no letter gets `g-` or `c-`. An empty one is `game` or `character`. It holds at most 64 characters. A second equal id gets `-2` |
| Character set | `utf-8` if BeipMU stores `UTF8`, else `iso-8859-1`. `CP1252` and `CP437` have no equal in mu |
| Anti-idle | BeipMU minutes become `anti_idle.seconds`, from 60 to 86400. Under 1 minute counts as 1, as BeipMU does. Over 1440 minutes: not imported |
| Pin question | Only `y` or `yes` pins. Each other answer, and the end of stdin, leaves no pin |
| A world that exists | Not changed. A second import adds only the new characters |
| A game that exists | Its host, port and TLS must agree. Its type, character set and pin stay |
| Check of a certificate | At most 10 seconds for each TLS game |
| Refusals | No server can store a password: the import writes nothing. A file that is not a BeipMU configuration: the import writes nothing |
| Untested | A real BeipMU file. The owner runs that test. The BeipMU source does not hold its string parser, so the escapes come from the files that it ships |

Where the change differs from the convention of the field: most client importers copy the
password into the new configuration, and follow the source on certificate checks. This import
does neither.

Not in the change:

- Triggers, aliases, keyboard macros, puppets, variables, logging and window settings. A later
  change imports rules and triggers from the same parse.
- An importer for TinyFugue files.
- A connect string with more than a login. The other lines are reported.

## Capabilities

### New Capabilities

- `world-import`: how mu reads the configuration of another client and makes worlds from it.

### Modified Capabilities

None. `mu world add` keeps its behavior.

## Impact

- `mu-core`: a new module that reads a BeipMU configuration, and a certificate check.
- `mu-cli`: the new command.
- `mu-proto`, `mu-server`: optional fields of `AddWorld`.
- Docs: the configuration guide, the secrets guide, and the importers and TLS decisions.
- No new third-party dependency.
