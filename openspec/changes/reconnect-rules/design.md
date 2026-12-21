# Design

## Context

See proposal.md, Why. The session of a world is one task, the loop `run` in `crates/mu-core/src/session.rs`. A drop goes through `down`, which asks `after_drop` for the wait. An automatic attempt goes through `on_attempt`, which calls `connect`. That function reads the secret inside the loop, and `on_attempt` puts the world into `Down` for each error. So one failed read ends the reconnect, and a read of 60 seconds blocks each command of the world.

The change `empty-prompt` (#616) edits the same file. It adds a match arm for `Inbound::Prompt` in `on_bytes` and one method. This change does not edit these places. The change that lands second takes the edit of the first and runs the tests of both.

## Goals / Non-Goals

**Goals:**

- One value of the error tells the session if a failed read can be tried again. The session reads no text.
- Each command and each new configuration acts at once during a read of an automatic attempt.
- The server knows a quit command from the line that it wrote, and not from the reply of the game.

**Non-Goals:**

- No change to a read for a `Connect` call. The loop still waits for it, as today.
- No new event kind, no new field in the protocol, and no new cause in the telemetry.

## Decisions

### D1: The error of a secret says if a person must act

`SecretError` in `crates/mu-core/src/secret.rs` gets the variant `Refused { reference, cause }`, with the same text as `Store`, and the method `needs_person`. The method is true for `Missing`, `Empty`, `NotUnicode`, `Unmaskable`, `LineBreak` and `Refused`, and false for `TimedOut` and `Store`. The match has no default arm, so a new variant does not compile without an answer.

In `crates/mu-server/src/secrets.rs`, the router gives `Refused` for a server with no Keychain and for a Keychain that needs a person. `token` returns the `SecretError` of its read, and the router builds the error of the `op://` reference from it: `Refused` if `needs_person` is true, else `Store`. The text stays as it is. `token` also checks its value with `check_new_password` of `crates/mu-core/src/secret.rs`, and an empty token, a line break or one to four stars gives `Empty`, `LineBreak` or `Unmaskable`. `op` then does not run. Each failure of `op` in `crates/mu-server/src/secrets/onepassword.rs` stays `Store`, also an `op` that is not installed, because an upgrade can remove the program for a moment.

Alternative: read the text of `op`. Runs of `op` 2.44.0 with made-up tokens gave the exit status 1 for each cause (explore.md, A1), and the texts are no contract (A2). The owner refused it (C1).

### D2: The read of an automatic attempt is a state of the connection

`Conn` gets the variant `Reading`, which holds the future of the read. `progress` polls it, as it polls the connect of `Connecting`, and gives the new step `Step::Secret`. `on_attempt` makes the same checks as today, takes the settings that wait, and starts the read. When the read ends with a secret, the session goes on with the second half of `connect`. The function `connect` splits into three parts for this: the checks, the read, and the open of the transport. A `Connect` call runs all three in a row.

The state that the API shows stays `reconnecting`. `Disconnect`, a retire and the stop of the server go through `down`, which drops the future. The wrap `KillOnDrop` in `crates/mu-server/src/secrets/onepassword.rs` then ends the process of `op`. A `Connect` call reads the secret itself. It replaces the state only when its read gave a secret, so a failed call changes nothing. `on_replace` takes the new settings and starts the attempt again with the new store. With `reconnect.mode = "off"`, it ends the attempt, as it ends a wait today.

If the world became stopped, held or retired, or lost its transport, during the read, the open of the transport refuses, and the world stops as today.

Alternative: keep the read inside the loop. A store that hangs then blocks `Disconnect` for 60 seconds at each attempt, and this change makes such attempts frequent. The owner asked for a wait that is easy to cancel.

### D3: One limit, and a count for each kind of failure

The session keeps `failed`, the failed attempts in a row, for the limit. It gets a second value, the kind of the last failure (`Connect` or `Secret`) and how many of this kind came in a row. A failure of the same kind adds one, and a failure of the other kind starts at one. A drop is of the kind `Connect`. A `Connect` call that starts a connect and a stable connection clear both values.

`after_drop` keeps the rules of a drop. The end of it, which asks for the limit and the wait, becomes a method that a failed read calls too. A failed read that needs a person ends the attempt as today, with the same text.

Alternative: one count for both. The first failed connect after five failed reads would then wait 32 seconds, which the owner did not choose (explore.md, C4).

### D4: The growing wait gets a factor

`Exponential` in `crates/mu-core/src/world/mod.rs` gets the field `factor`, 2 by default, so its other user, the retry of the journal, keeps its waits. The power uses `checked_pow` and falls back to the cap. `Backoff` gets `secret_factor` and `secret_max`, and the method `secret_wait`. A method `with_secret` sets the two values and checks their ranges, so the calls of `Backoff::new` stay. A first wait over `secret_max` gives `secret_max` and no error, because a file with `reconnect.initial = 900` and `reconnect.max = 900` loads today and must load after an upgrade.

Alternative: the crate `backon`, which `mu-client` uses. `Exponential` exists in this crate already, with the random extra time of the spec.

### D5: The text names the wait

The event of a failed read is the text of the error, then `, and the next attempt is in <time>`. A small pure function in `crates/mu-core/src/session.rs` writes the time, in whole seconds below 120 and in whole minutes from there on. The last attempt keeps the text of today, `and the world stops after <n> attempts`. No library is needed for two units, and the crate that formats times in `mu-tui` is no dependency of `mu-core`.

### D6: `quit_pattern` is a top field of a layer

It follows `line_break`, the other quirk with one value: the fields and the two field lists in `crates/mu-core/src/world/layer.rs`, the check in `check.rs`, the path list and the merge in `resolve.rs`, the resolved world and `changes_from` in `mod.rs`, and `value_of` in `crates/mu-cli/src/world.rs`. `compile` of `crates/mu-core/src/rules.rs` builds the regex, as for a line rule. The resolved world holds an `Option`, and an empty text gives none. The types `tinymux.toml`, `aresmush.toml` and `evennia.toml` set the pattern.

A shared plugin can set the field, as it can set `line_break` and `reconnect` today. The field can only keep a world down, and it sends nothing.

Alternative: a list of commands, as `names.commands` has. The owner chose a regex (explore.md, C7).

### D7: The session marks a quit command before the write

In the case `Command::Send` of `handle`, after the input functions, the session matches the final text and sets the new field `quit` of `Live` before `write_line`. The field has two forms: the quit is in its write, or its write ended at a time. The session sets the time after the write. So a quit whose write fails or runs out of time counts too, although the limit of a write is 10 seconds as well. If the match gave an error, the session records it after the write and before the input, so a journal that fails does not hold the line back. The lines of the server do not go through this case. A new connection starts with a new `Live`, so an old quit never counts. The match runs under `guarded_captures` with the text cut to `match_kib`, as the patterns of the list of players do. Its guard is a field of `Live`, so a pattern that is off comes back at the next connect.

`apply_live` takes a new pattern at a reload. A changed pattern gets a new guard.

### D8: A close within 10 seconds of a quit rests

`down` reads `quit` from the connection that it takes. If the cause is `Closed` or `Lost`, and the quit is still in its write or its write ended at most 10 seconds ago, `after_drop` gives `Rest`. The cause, the text of the event and the value of `mu.connection.end` stay `closed` or `lost`, because they tell what the network did. No new entry or exit point exists, so the telemetry does not change.

### D9: No migration

The change adds three optional keys to the configuration files. Each older file loads with the same meaning, so it changes no format of stored data in the sense of `contributing/stored-data.md`, and it needs no step in `crates/mu-server/src/migrate.rs`. The journal, the secret items and the file of the pictures do not change.

### Source files

- `crates/mu-core/src/session.rs`
- `crates/mu-core/src/secret.rs`
- `crates/mu-core/src/portal.rs`
- `crates/mu-core/src/world/mod.rs`
- `crates/mu-core/src/world/layer.rs`
- `crates/mu-core/src/world/check.rs`
- `crates/mu-core/src/world/resolve.rs`
- `crates/mu-core/src/world/types/tinymux.toml`
- `crates/mu-core/src/world/types/aresmush.toml`
- `crates/mu-core/src/world/types/evennia.toml`
- `crates/mu-server/src/secrets.rs`
- `crates/mu-cli/src/world.rs`
- `crates/mu-core/tests/connection.rs`
- `crates/mu-core/tests/scripts.rs`
- `crates/mu-core/tests/world_config.rs`
- `crates/mu-cli/tests/connection.rs`
- `crates/mu-cli/tests/world_config.rs`
- `crates/mu-cli/tests/live_settings.rs`
- `crates/mu-cli/tests/secret_verb.rs`
- `docs/src/content/docs/guides/configuration.md`
- `docs/src/content/docs/guides/secrets.md`
- `docs/src/content/docs/decisions/world-type-profiles.md`

## Risks / Trade-offs

- [An item that is gone from 1Password gets 30 reads over 4 to 5 hours] → The owner accepted it (explore.md, R1). Each event names the cause, and `world-disconnect` ends it.
- [A world with no limit reads for ever] → The cap of 600 seconds keeps it near 144 reads a day, below the 1,000 requests a day of 1Password for a personal or family account.
- [The network fails within 10 seconds of a `QUIT` that the game ignored, and the world stays down] → The owner accepted it (R3). The state shows `disconnected`.
- [The split of `connect` changes the order of the checks] → The tests for a stop and a retire in `crates/mu-core/tests/portal.rs`, and for a replace in that file and in `crates/mu-core/tests/connection.rs`, stay and must pass with no edit.
- [Two changes edit `session.rs`] → See Context.

## Requirement map

| Requirement | Decision |
|---|---|
| A failed read of the secret gets more attempts | D1, D2, D3 |
| The waits after a failed read of the secret | D3, D4 |
| The event of a failed read names the next attempt | D5 |
| A command ends a read of the secret at a reconnect | D2 |
| A close after a quit command is a wish of the player | D7, D8 |
| A quit pattern that fails counts as no match | D7 |
| A reconnect stops when the secret is gone | D1, D3 |
| A world reconnects after a drop | D3, D8 |
| The wait before each attempt grows | D3, D4 |
| The quit pattern is a regex | D6, D7 |
| Each built-in type sets a quit pattern | D6 |
| Built-in types set only quirks and line rules | D6 |
| The tables and arrays of a layer | D4, D6 |
| Each value is in its range | D4 |
| The connection fields have defaults | D4 |

## Reuse

- The state `Reading` follows `Connecting` in `crates/mu-core/src/session.rs`.
- The waits use `Exponential` of `crates/mu-core/src/world/mod.rs`.
- The regex uses `compile` and `MatchGuard` of `crates/mu-core/src/rules.rs`, and `guarded_captures` of `crates/mu-core/src/player_names.rs`.
- The compare of two patterns by their text follows `crates/mu-core/src/world/quote.rs`.
- The tests use `ScriptedGame`, the paused clock and `EnvSecretStore::with_lookup` as `crates/mu-core/tests/connection.rs` does, and the fake `op` of `crates/mu-server/tests/support/fake_op.py` with no edit.

## Invariants

- I1: Only an error whose `needs_person` is true ends the reconnect before the limit. Enforced: `crates/mu-core/src/session.rs`. Test: `each_cause_that_a_person_must_repair_stops` and `a_store_that_fails_for_a_moment` in `crates/mu-core/tests/connection.rs`.
- I2: No wait after a failed read is more than 1.2 times `secret_max`, and no count makes the wait panic. Enforced: `crates/mu-core/src/world/mod.rs`. Test: `the_largest_secret_waits` and the property test `each_secret_wait_is_in_its_bounds` in `crates/mu-core/src/world/mod.rs`.
- I3: A line that the server sends on its own never keeps a world down. Enforced: `crates/mu-core/src/session.rs`. Test: `an_anti_idle_quit_reconnects` in `crates/mu-core/tests/connection.rs`.
- I4: An error of the quit pattern never holds back the line. Enforced: `crates/mu-core/src/session.rs`. Test: `a_quit_pattern_over_the_limit` in `crates/mu-core/tests/connection.rs`.

## Not covered

- A world with `autoconnect = true` whose read fails at the start of the server stays disconnected, as today. The owner left it out (explore.md, C6).
- A `Connect` call still blocks the world while it reads the secret, for up to 60 seconds, as today.
- A read of the Keychain runs on a thread that nothing can stop. `Disconnect` acts at once, and the thread ends by itself later.
- A player who quits on a dead link gets a new connection if the link fails more than 10 seconds after the command.
- A quit command that the game does not know, such as `quit` on TinyMUX, still counts for 10 seconds.
- A quit command inside a text of several lines does not count when `line_break` joins the lines, because the game gets one line that is not the command.
- The state `reconnecting` during a read shows the time of the attempt that runs, which is past.
