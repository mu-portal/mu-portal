# Proposal

## Why

One failed read of a password ends the automatic reconnect of a world for good, also when the secret store could not be reached for only a moment (#612). A player who leaves a game with its command, such as `QUIT`, is logged in again at once (#617). Both bugs are what the requirement "A world reconnects after a drop" asks for today, so the repair changes the requirement. This change is tracked by #612 and closes #612 and #617.

## What Changes

- A failed read of the password at an automatic attempt no longer ends the reconnect, unless `mu` itself knows that only a person can repair it. Such causes are a missing variable or Keychain item, a password that is empty or cannot be used, and a Keychain that the server does not have or that asks for a person. Each failure of `op`, each read that runs out of time and each other error of a store gets more attempts.
- A failed read counts as one failed attempt, beside the failed connects, and `reconnect.attempts` limits both together.
- After a failed read the waits grow faster and longer than after a failed connect: 1 s, 4 s, 16 s, 64 s, about 4 minutes, and then 10 minutes. Two new fields set them: `reconnect.secret_factor` and `reconnect.secret_max`. The step that failed last decides which waits apply.
- The disconnect line of a failed read names the secret reference, the cause and the time to the next attempt.
- `Disconnect` and `Connect` act at once while an automatic attempt reads the password. Today they wait for the end of the read, for up to 60 seconds.
- A close by the game, or a lost connection, in the 10 seconds after a quit command is a wish of the player, so the world stays down. The new field `quit_pattern`, a regex, says which line is a quit command. Each built-in type sets `(?i)^quit$`.
- **BREAKING**: a world of a built-in type no longer connects again after `QUIT`. To get the old behavior, set `quit_pattern = ""` in the game file.

What you notice:

- New keys and defaults: `quit_pattern` (from the type, or none), `reconnect.secret_factor = 4` from 1 to 10, and `reconnect.secret_max = 600` from 1 to 86400 seconds.
- With the defaults, a world whose password cannot be read tries for 4 to 5 hours and then stops after 30 attempts. This is also so when the item is gone from 1Password, because the text of `op` does not tell the server the cause in a way that it can trust.
- With `reconnect.attempts = 0`, such a world never stops and reads about 144 times a day. 1Password allows 1,000 requests a day for the service accounts of a personal or family account.
- The quit command also counts when an alias or a script sends it. The own lines of the server, such as the anti-idle line, never count.
- The limit of 10 seconds is fixed and has no field.
- `quit` in small letters counts on TinyMUX too, although TinyMUX does not know it. The game then does not close, so nothing happens.
- A shared plugin can set `quit_pattern`, as it can set the table `reconnect` today.
- The text of the disconnect after a quit command stays `the game closed the connection`.

Differs from the convention of the field: most MUD clients do not reconnect after any close by the game, or reconnect after each one. Here the line that the player sent decides.

Not tested: no live game of PennMUSH or RhostMUSH proves the quit command, because the live tests have no such game. No test reaches the real 1Password service.

No new client command, verb or term of the glossary, so the command reference, the glossary and the decision page Command names stay as they are.

Not in this change:

- A world with `autoconnect = true` whose password read fails at the start of the server. It stays disconnected, as today, and gets its own issue.
- A read of the password at a `Connect` call. It still fails the call.
- A notice of the client in the alert bar for a failed read.
- A classification of the text of `op`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `world-connection`: which failed reads end the reconnect, the waits after a failed read, the text of its event, the commands during a read, and the quit command.
- `world-config`: the fields `quit_pattern`, `reconnect.secret_factor` and `reconnect.secret_max`, and the pattern of each built-in type.

## Impact

- `crates/mu-core`: the session, the errors of a secret, the wait policy and the fields of a layer.
- `crates/mu-server`: the router of the secret stores gives the kind of each failure.
- `crates/mu-cli`: `mu world show` prints the new fields.
- The guides Configuration and Secrets, and the decision page on the world types.
- The change `empty-prompt` (#616) edits `crates/mu-core/src/session.rs` too. The change that lands second takes the edit of the first.
- No change to the API, the journal or the format of stored data, so no migration. No new dependency.
