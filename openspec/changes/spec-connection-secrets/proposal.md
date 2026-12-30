# Proposal

## Why

Six follow-up issues changed code, and the specs still describe the state before (issue #1110, which this change closes). A reader of the specs gets a wrong answer about a failed read of a password, a corrected pattern, a refused character set, the watcher of the scripts and a long stream name.

## What Changes

- #613: the error of a failed 1Password read holds `…` where the text of `op` repeats the secret reference.
- #520: a reload that changes `names.who` turns each pattern of the player list on. A reload that changes `quit_pattern` turns the quit pattern on.
- #729: a connect that the server makes by itself gets the attempts of a reconnect after a failed read of the secret. It also starts the count of the waits again. A reload reports such a failed read.
- #515: the message of a refused character set says that mu still uses the set. A late answer to a closed request gives no message.
- #394: the watcher of the scripts does not start if another user can write the configuration directory or its `scripts/`.
- #465: the script error of a bad stream name holds at most the first 64 bytes of the name. After a reload that changes the line rules, a bad name gives a new error.

Not in this change:

- A change to behavior.
- An error of a connect that does not name the secret reference. The draft text in #613 asks for it, but the merged code names the reference in each such error. So the requirements in `world-connection` that name the reference are true and stay.
- A time limit for a `CHARSET` request that the game never answers (#515). The code has none.
- The password mask of #465, which the owner dropped.

### Choices that the owner notices

None in use, because `mu` does the same as before. The new texts are the choices, and the owner reads each one before the design.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `secret-stores`: the error of a failed 1Password read names the reference one time.
- `world-connection`: a connect by the server gets attempts after a failed read, and a reload turns a corrected quit pattern on.
- `world-sessions`: a reload reports a world whose secret it cannot read, and the watcher of the scripts needs directories that only their owner can write.
- `telnet-protocol`: the message of a refused character set, and the late answer to a closed request.
- `player-names`: a reload turns a corrected pattern of the list on.
- `line-rules`: the script error of a bad name has a limit.

## Impact

Six spec files, and tests in `crates/mu-cli/tests/`, `crates/mu-core/src/rules.rs` and `crates/mu-server/src/secrets/onepassword.rs` for the scenarios that have none. The tests of the fake `op` get one shared helper. No code of `mu` changes, and no change that a user can see, so no change note.
