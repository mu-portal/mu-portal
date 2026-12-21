---
name: reconnect-rules
mode: short
status: adopted
recall: done
---
# Exploration: reconnect-rules

## Problem

Question: When does a world connect again by itself after a failed read of its password, and after the player leaves the game with the command of the game?

Why: Issues #612 and #617. A short network fault ends the reconnect of a world for good, because one read of the password failed. A player who types `QUIT` is logged in again at once.

If nothing is done: A world with its password in 1Password stays disconnected after a network fault, for more than four hours in the case of #612. A player can leave a game only with the client command `world-disconnect`.

- K1: Both rules are in the requirement "A world reconnects after a drop" of `world-connection`, so one change edits it.
- K2: The live server of the owner and its files stay untouched. Each proof uses a fake game and a fake store.
- K3: The change `empty-prompt` (#616) edits `crates/mu-core/src/session.rs` at the same time.
- K4: A sent line is not a possible password (engram zvtgrwe9b3).

## Assumptions

| id | assumption | if false | status | evidence | memory |
|---|---|---|---|---|---|
| A1 | The exit status of `op` does not tell a store that cannot be reached from a refused access | the server can classify by the exit status | tested | `op` 2.44.0 with made-up tokens and a clean environment: a token of a bad form, a host with no DNS name, a refused port, a closed proxy and a bad reference each ended with status 1. A missing item was not tested, because it needs a real account | none: the design holds it |
| A2 | The text of `op` is no contract | the server can read the marker `Network:` of the text | accepted | The three network failures held `Network:` and the others did not. A search of the 1Password documentation with Context7 found no list of the texts or of the exit statuses. The operator chose a rule that does not read the text | none: no hard choice depends on it |
| A3 | A read each 10 minutes stays under the limits of a service account | a world with no limit of attempts uses up the daily limit | tested | https://www.1password.dev/service-accounts/rate-limits: 1,000 requests in 24 hours for a personal or family account. One read each 10 minutes is 144 a day, and a command of `op` can make more than one request | none: the design holds it |
| A4 | The session writes the line of a player and of a handler in one place, after the input functions | the quit pattern misses an alias or a script | tested | The case `Command::Send` of `handle` in `crates/mu-core/src/session.rs`. The anti-idle line, the command of the list of players and the login line do not go through it | none: the code holds it |
| A5 | `Connect` and `Disconnect` work while a world waits | the player cannot cancel a wait of 10 minutes | tested | The tests `connect_during_a_wait` and `disconnect_during_a_wait` in `crates/mu-core/tests/connection.rs` | none: a test holds it |
| A6 | `QUIT` or `quit` closes the connection on each family with a built-in type | the pattern of a type is wrong | accepted | The live game tests send `QUIT` on TinyMUX, and `quit` on AresMUSH and Evennia, and wait for the close. No live test covers PennMUSH and RhostMUSH, which get the pattern from `tinymux` | none: no hard choice depends on it |

## Choices

| id | question | answer | decided | hard | notice | shown |
|---|---|---|---|---|---|---|
| C1 | Which failed read of the password ends the reconnect at once? | Only one that `mu` itself knows a person must repair: a missing variable or Keychain item, a password that is empty or cannot be used, a Keychain that needs a person. Each failure of `op`, each read that ran out of time and each other error of a store gets more attempts. The server does not read the text of `op` | operator | no | yes | yes |
| C2 | How many attempts? | A failed read is one failed attempt and counts to `reconnect.attempts`, with failed connects. With 0 there is no limit | operator | no | yes | yes |
| C3 | How long are the waits after a failed read? | They grow by `reconnect.secret_factor`, 4 by default, from 1 to 10, up to `reconnect.secret_max`, 600 seconds by default, from 1 to 86400. The first wait is `reconnect.initial`. If that is greater than `secret_max`, the wait is `secret_max` | operator | no | yes | yes |
| C4 | Which waits apply when reads and connects both fail? | The step that failed last sets the wait. Each kind grows from its own first wait, and starts again after a failure of the other kind | operator | no | yes | yes |
| C5 | What does the player see? | The state `reconnecting`, and for each failed read a disconnect line that names the reference, the cause and the wait. The last line names the count of attempts | operator | no | yes | yes |
| C6 | A world with `autoconnect` whose read fails at the start of the server? | Not in this change. It gets its own issue | operator | no | yes | yes |
| C7 | How does the server know that the player asked for the close? | The sent line matches `quit_pattern`, a regex. Each built-in type sets `(?i)^quit$`. A later layer can replace it. A world whose layers set none has none | operator | no | yes | yes |
| C8 | How long does the command count? | 10 seconds, fixed. A lost connection counts as a close does | operator | no | yes | yes |
| C9 | Does the line of an alias or a script count? | Yes. The server reads the line that goes to the game, from a player or a handler. Its own lines never count | operator | no | yes | yes |
| C10 | How does a layer turn the pattern of its type off? | With an empty text | agent | no | yes | yes |
| C12 | Can the player cancel while a read of an automatic attempt runs? | Yes. `Disconnect` ends the read at once, and `Connect` starts a new connect. The operator asked for a wait that is easy to cancel, and this row extends that to the read | agent | no | yes | yes |
| C11 | One change or two? | One. Both rules edit the same requirement and the same function | operator | no | no | yes |

## Triggers

| trigger | answer | reason |
|---|---|---|
| stores | yes | Three new keys of the configuration files: `quit_pattern`, `reconnect.secret_factor` and `reconnect.secret_max` |
| adds | no | The regex, its guard, the growing wait and the fields of a type exist in the repository already |
| hard | no | The keys are new and optional. A later rename of a key is one step in `STEPS` of `crates/mu-server/src/migrate.rs` |
| visible | yes | A world waits where it stopped before, and stays down where it came back before |
| breaks | yes | A world no longer comes back after `QUIT` |

## Stored names

| id | name | renamed | moved | copied | merged | made again |
|---|---|---|---|---|---|---|
| N1 | `quit_pattern` in a layer file | A rename of the world moves its file, and the key stays in it | The key can move to a file of another layer, and the order of the layers decides | Each copy is its own value | The later layer replaces the value | A new file has no key, and the type gives the pattern |
| N2 | `reconnect.secret_factor` and `reconnect.secret_max` in a layer file | As N1 | As N1 | As N1 | As N1, for each key apart | A new file has no key, and the default holds |

## Walkthrough

- The player has the world `alpha/aria` of the type `tinymux`, with its password in 1Password. The status line shows `alpha/aria connected`.
- The network goes away. The output shows the lost connection, and the status line shows `reconnecting`.
- One second later the server runs `op`, which fails. The output shows a line with `op://MUSH/aria/password`, the text of `op` and `the next attempt is in 1 s`. The next lines name about 4 s, 16 s, 64 s, 5 min and then 10 min.
- The network comes back. The player can wait, or run `/world-connect` to try at once, or run `/world-disconnect` to stop.
- The read works, the world connects and logs in.
- The player types `QUIT`. The game says goodbye. The output shows `the game closed the connection`, and the status line shows `disconnected`. No new connection comes.
- The player runs `/world-connect` to play again.

## Risks

| id | risk | outcome | evidence |
|---|---|---|---|
| R1 | An item that is gone from 1Password gets 30 reads over more than 4 hours | accepted | The operator chose C1 with this cost in the question |
| R2 | A world with no limit of attempts uses up the daily limit of 1Password | designed-out | C3 and A3 |
| R3 | The network fails in the 10 seconds after a `QUIT` that the game ignored, and the world stays down | accepted | The operator chose C8. The state shows `disconnected`, and `world-connect` connects |
| R4 | A read of 60 seconds that runs out of time blocks the session, so a `Disconnect` waits for its end | designed-out | C12. The read of an automatic attempt becomes a state of the session that a command can end |
| R5 | A bad pattern takes too long on a line | designed-out | The guard of the patterns of the list of players turns a slow pattern off and records a script error |

## Attack

| check | looked at | found |
|---|---|---|
| premise | A1 to A6, C1, C7, N1, N2 | none |
| old-data | Triggers stores, N1, N2: a file with no new key loads as before, also with `reconnect.initial` over 600 | none |
| evidence | A1 to A6 against the runs of `op` and the answers of the operator | none |
| cells | C1 to C12, columns hard and notice | none |
| undecided | Walkthrough, R4, C5, C12 | none |
| unasked | C3 (the operator asked for the settings), C10 | none |
| prior-art | Triggers adds | none |
| contradiction | C2 against C4, C1 against R1, C8 against C9 | none |

## Objections

None.

## Not yet specified

None.
