# Design

## Context

The server owns the configuration and the secret store. `AddWorld` checks a new world with the
checks of the files, stores a given password and writes the files. The server listens only on a
private Unix socket, so the client and the server are on one machine.

BeipMU is public source under the MIT license. `src/Root.prp` names each property, and
`src/ConfigParser.cpp` reads the lines. The string parser is not in that repository.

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

### D4: A login needs a password that the import can separate

The import takes the first line of `Connect` that has one of these forms, after it removes a
`/delay <time> "..."` around the line:

1. The line holds `%PASSWORD%`, does not start with `/`, and `Password` is set. The template is
   the line with `{login}` and `{password}` in place of the placeholders.
2. The line is three words: a connect word (`connect`, `conn`, `con`, `co`, `cd` or `ch`), a
   name (a word, a quoted name or `%NAME%`) and a password word. The template is the connect
   word, `{login}` and `{password}`, with quotes around `{login}` if the line had them.

Any other line gives no login. So no unknown text goes into a file, because it can hold a
password. A template that holds the password text is refused too.

### D5: The plan holds each password as a secret

The plan keeps a password in `Secret`, which does not print. The notes of the plan are an enum
with no free text from a connect string. So no output can hold a password.

### D6: The command checks the certificate and asks

For each TLS game that has a world to add, the command connects one time with the roots of the
system. If the roots reject the certificate for a cause that a pin can accept, it connects again
with that fingerprint as the pin. If that works, it asks. The check is the engine's own TLS
transport, so the answer equals the later connect. The server and the command run on one
machine, so they use the same roots. A remote server needs this check in the server.

The command reads the answer from stdin, as `mu world password` reads a password. The TLS
decision rejects a pin that nobody sees. This pin is one that the owner accepts.

### D7: An existing world is skipped before any work

The command asks `ListWorlds` first. It skips each id that exists, so a second run stores no
password and asks no question.

### D8: AddWorld takes the settings as optional fields

`AddWorldRequest` gets `tls_pin`, `charset`, `autoconnect` and `anti_idle`, and `NewLogin` gets
`template`. `charset` and `tls_pin` go to a new game file. For a game that exists they must
equal its values, as `host` does. The other fields go to the character file. A write of the
files by the command was the other choice, and the configuration store forbids it.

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
| The import makes one world for each character | D1, D2, D3, D8 |
| The login comes from the connect string | D4, D8 |
| A password goes only to the secret store | D1, D5 |
| The import takes the connection settings | D3, D8 |
| The import asks before it pins a certificate | D6 |
| The import changes no world that exists | D7, D8 |
| The import reports what it does not take | D2, D3 |
| A dry run writes nothing | D1, D2 |

## Reuse

- `crates/mu-core/src/import/beipmu.rs` (new): the value checks of `crates/mu-core/src/world/check.rs`.
- `crates/mu-cli/src/world_import.rs` (new): the calls, the store check and the report of `crates/mu-cli/src/world.rs`, and the stdin read of `crates/mu-cli/src/password.rs`.
- The certificate check: `TlsTransport` in `crates/mu-core/src/tls.rs`.
- The new fields: `NewGame`, `NewLogin` and `character_text` in `crates/mu-core/src/world/new_files.rs`, and `plan_add` in `crates/mu-server/src/store/worlds.rs`.

## Invariants

- I1: No password of the BeipMU file is in a file of the configuration directory or in the output. Enforced: `crates/mu-core/src/import/beipmu.rs`. Test: `no_output_and_no_file_holds_a_password`.
- I2: A parse error holds no text of the file. Enforced: `crates/mu-core/src/import/beipmu.rs`. Test: `a_parse_error_names_only_the_line`.
- I3: The import replaces no file. Enforced: `crates/mu-server/src/store/worlds.rs`. Test: `a_second_import_changes_nothing`.
- I4: The import writes a pin only after a yes. Enforced: `crates/mu-cli/src/world_import.rs`. Test: `no_answer_leaves_no_pin`.

## Not covered

- A login over two prompts (name, then password, on two lines): no MU server of the built-in types uses it. The world logs in by hand.
- A login form with no password, such as a guest: mu needs `{password}` in a template.
- A connect word of a game with its own login command and a literal password: the import cannot find the password in it.
- A file of a BeipMU older than the current format, with `Port` apart from `Host`: BeipMU writes the current format when it saves.
- Commands of `Connect` after the login, and `/delay`: mu has no setting for them.
- `IPV4`, `Pueblo`, `MCP`, `MCMP`, `Prompts` and `LimitTelnetCharset`: they are no settings of mu.
