# Design

## Context

The server owns the configuration and the secret store. `AddWorld` checks a new world with the
checks of the files, stores a given password and writes the files. The server listens only on a
private Unix socket, so the client and the server are on one machine.

BeipMU is public source under the MIT license. `src/Root.prp` names each property, and
`src/ConfigParser.cpp` reads the lines. The string parser is not in that repository. The facts
about BeipMU in this design come from that source at commit `c2ab548`, and from its
`Assets/SampleConfig.txt`.

## Goals / Non-Goals

**Goals:**

- Worlds that connect with no hand edit, for each login form of D4.
- A parse that a later change can use for triggers and rules.

**Non-Goals:**

- A general BeipMU model. The import reads only the fields of D3.
- A reader for another client.

## Decisions

### D1: The command reads the file, and the server writes each world

`mu world import beipmu <FILE>` reads the file, and calls `AddWorld` one time for each world.
So each world passes the same checks as `mu world add`, and only the server writes a file or a
secret. An import inside the server was the other choice. It needs a new call that carries the
whole file, with each password, and a question about a pin cannot come from it.

### D2: One module of mu-core holds the BeipMU rules

`mu-cli` only composes. The module reads the text into a tree of scopes and values, then makes a
plan: the worlds and the notes. The tree keeps each scope, so a later change reads triggers from
it. No library reads this format.

The tree takes each line as BeipMU writes it: `Key=Value`, `A.B=Value`, a scope name before
`{`, an unnamed `{`, and a comment that starts with `;`. A quoted string takes the escapes
`\"`, `\\`, `\n`, `\r` and `\t`. Another escape makes the value unreadable: the plan drops that
field and reports it, and does not guess a password. A line of another form stops the parse with
its number and no text.

### D3: The fields that the import reads

Under `Connections.Shortcuts.<server>`: `Host`, `TLS`, `Encoding`, and each
`Characters.<character>` with `Connect`, `Password`, `ConnectAtStartup`, `IdleEnabled`,
`IdleTimeout` and `IdleString`. It counts `Triggers`, `Aliases`, `KeyboardMacros2` and
`Puppets`. `VerifyCertificate` is not read, because mu always verifies (D6).

A `TLS` value other than `true`, `t`, `false` or `f` gives no world for its server and a note,
because plain TCP would send the password in clear.

`CP1252` is the default of BeipMU, so it maps to `iso-8859-1` with no note. A note for it
would name most servers. Each other set that mu lacks, such as `CP437`, has a note.

### D4: A login needs a password that the import can separate

An empty `Password` counts as not set. The import takes the first line of `Connect` that has one
of these forms, after it removes a `/delay <time> "..."` around the line:

1. The line holds `%PASSWORD%`, and `Password` is set. Its first word is a connect word, and
   each other word is `%NAME%` or `%PASSWORD%`, alone or in quotes. The template is the line
   with `{login}` and `{password}` in place of the placeholders.
2. The line holds no `%PASSWORD%` and is three words: a connect word (`connect`, `conn`, `con`, `co`, `cd` or `ch`), a
   name (a word, a quoted name or `%NAME%`) and a password word that is no `%...%` placeholder.
   The template is the connect word, `{login}` and `{password}`, with quotes around `{login}` if
   the line had them.

Any other line gives no login. So no unknown text goes into a file, because it can hold a
password. A form 1 line also gives no login if its template holds the password outside its
connect word and its placeholders, because the template goes into the file. A password with a
brace counts with the placeholders in. The text counts as one, because a password can hold a
space, and a line can have other separators. A line with no connect word counts as a whole. A
form 2 line gives no login if a word other than a whole `%NAME%` holds `%NAME%`. For
the same reason, an `IdleString` that holds the password of its character gives no anti-idle
line. A login name that equals the password stays: it is the
name of the character, as with a guest login.

### D5: The plan holds each password as a secret

The plan keeps a password in `Secret`, which does not print. The notes of the plan are an enum
with no free text from a connect string. So no output can hold a password.

### D6: The command checks the certificate and asks

For each new TLS game that has a world to add, the command connects one time with the roots of
the system. If the roots reject the certificate for a cause that a pin can accept, it connects
again with that fingerprint as the pin. If that works, it asks. The check is in
`mu_core::tls` and uses the engine's own TLS transport: it takes the fingerprint and the cause
from the verifier, and parses no refusal text. So the answer equals the later connect. It stops
after 10 seconds. The server and the command run on one machine, so they use the same roots. A
remote server needs this check in the server.

The pin step takes the result of the check as its input. The command reads one echoed line of
stdin with `password::first_line`, also on a terminal. Only `y` and `yes` pin. The TLS decision
rejects a pin that nobody sees. This pin is one that the user accepts.

### D7: An existing world or game is not changed

The command asks `ListWorlds` first, which also gives the configuration directory of the
server. A world exists if the list holds it or its character file is there. The command skips
it, so a second run stores no password and asks no question. A game exists if the list holds a
world of it or its game file is there, so a game with no character counts too. For it, the
command sends the host, the port and TLS, so another address refuses the add. It sends no type,
no character set and no pin, so the settings of the game stay, and it asks no pin question.

### D8: AddWorld takes the settings as optional fields

`AddWorldRequest` gets `tls_pin`, `charset`, `autoconnect` and `anti_idle`, and `NewLogin` gets
`template`. `charset` and `tls_pin` go to a new game file. For a game that exists, a value that
the request holds must equal the value of the game, as `host` does. The other fields go to the
character file. A write of the files by the command was the other choice, and the configuration
store forbids it.

### D9: The id of a world comes from the two names

A part of an id is the name in lowercase, with each run of characters outside `a-z` and `0-9`
as one `-`, and no `-` at an end. An empty part is `game` or `character`. A part that does not
start with a letter gets `g-` or `c-` in front. The part is cut to `PART_MAX` of `mu_config`.
A second equal part gets `-2`, then `-3`, and the base is cut so that the whole part fits. Game
parts are unique in the file, and character parts are unique in their game. Each id goes
through `WorldId::from_str`.

### D10: How rules and triggers come later

The change that imports rules reads the same tree. This table is the plan for it.

| BeipMU | mu |
|---|---|
| `Connections.Triggers` | `[rules.*]` of each type that the import uses |
| `Triggers` of a server | `[rules.*]` of its game file |
| `Triggers` of a character | `[rules.*]` of its character file |
| `FindString.MatchText` with `RegularExpression` | `pattern`. BeipMU uses PCRE2, so a pattern that does not compile is reported |
| Plain `MatchText`, `MatchCase`, `StartsWith`, `EndsWith`, `WholeWord` | `pattern` with the text escaped, `(?i)`, `^`, `$`, `\b` |
| `Spawn.Title`, `Spawn.CaptureUntil` | `stream`, `until` |
| `StopProcessing` | `stop` |
| `Disabled` | not imported |
| Child `Triggers` | rules after their parent |
| `Gag`, `Color`, `Style`, `Paragraph`, `Sound`, `Toast`, `Speech`, `Send`, `Filter`, `Avatar`, `Stat`, `Script`, `Activate` | mu rules have no such action: reported |
| `Aliases`, `KeyboardMacros2` | mu has no rule for input: reported |

## Risks / Trade-offs

- [The string escapes are inferred] → D2 drops a value with an unknown escape and reports it.
  The owner's run shows each world with no login.
- [A pin accepts the certificate that the game shows at that time] → The command shows the
  fingerprint and asks, and the guide says to compare it.
- [A build of `mu` with no signature cannot read its Keychain items after a new build] → The
  guide already says to use `mise run build`.

## Requirement map

| Requirement | Decision |
|---|---|
| The import makes one world for each character | D1, D2, D3, D8, D9 |
| The login comes from the connect string | D4, D8 |
| A password goes only to the secret store | D1, D5 |
| The import takes the connection settings | D3, D8 |
| The import asks before it pins a certificate | D6 |
| The import changes no world that exists | D7, D8 |
| The import reports what it does not take | D2, D3, D10 |
| A dry run writes nothing | D1, D2 |

## Reuse

- `crates/mu-core/src/import/beipmu.rs` (new): the value checks of `crates/mu-core/src/world/check.rs`, and `WorldId` and `PART_MAX` of `crates/mu-config/src/world_id.rs`.
- `crates/mu-cli/src/world_import.rs` (new): the calls of `crates/mu-cli/src/world.rs`. The store check of `add` and the print of the failure notices move to `pub(crate)` helpers there, and `add` and the import both call them. The answer is read by `first_line` of `crates/mu-cli/src/password.rs`, made `pub(crate)`.
- The certificate check: `TlsTransport` in `crates/mu-core/src/tls.rs`.
- The new fields: `NewGame`, `NewLogin` and `character_text` in `crates/mu-core/src/world/new_files.rs`, and `plan_add` in `crates/mu-server/src/store/worlds.rs`.

## Invariants

- I1: No password of a login is in a file of the configuration directory or in the output, apart from the text of a name (D4). Enforced: `crates/mu-core/src/import/beipmu.rs`. Test: `no_output_and_no_file_holds_a_password`.
- I2: A parse error holds no text of the file. Enforced: `crates/mu-core/src/import/beipmu.rs`. Test: `a_parse_error_names_only_the_line`.
- I3: The import replaces no file. Enforced: `crates/mu-server/src/store/worlds.rs`. Test: `a_second_import_changes_nothing`.
- I4: The import writes a pin only after a yes. Enforced: `crates/mu-cli/src/world_import.rs`. Test: `no_answer_leaves_no_pin`.

## Not covered

- A login over two prompts (name, then password, on two lines): no MU server of the built-in types uses it. The world logs in by hand.
- A login form with no password, such as `connect guest`: mu needs `{password}` in a template.
- A server that the user adds in BeipMU before another server of the same id: it takes the id without `-2`. The address check refuses the add then.
- A connect word of a game with its own login command and a literal password: the import cannot find the password in it.
- A file of a BeipMU older than the current format, with `Port` apart from `Host`: BeipMU writes the current format when it saves.
- Commands of `Connect` after the login, and `/delay`: mu has no setting for them.
- `IPV4`, `Pueblo`, `MCP`, `MCMP`, `Prompts` and `LimitTelnetCharset`: they are no settings of mu.
