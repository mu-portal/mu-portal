# Design

## Context

See `proposal.md` for the reason. The code that the spec deltas describe is merged. The operator read each new text on 2026-12-30 and agreed to it. A trial of the built binary on the same day gave the output that the new scenarios of `mu secret check` and `mu config reload` state.

Five scenarios have no test that decides all of their THEN lines:

- "The text of op repeats the reference" has only a unit test of the function that cleans the text.
- "A new world whose variable is not set" has a binary test that does not look at the name of the variable, the missing promise of another try, or the state of the world.
- "A new world whose store cannot be reached" and "Autoconnect turns on while the store cannot be reached" have no test of `mu config reload`.
- "A reload of the rules" has only unit tests of the function that clears the reported errors.

## Goals / Non-Goals

**Goals:**

- Each requirement of the deltas matches the merged code.
- A test decides each scenario of the deltas.

**Non-Goals:**

- A change to the code of `mu`. If a new test fails, the work stops, and the owner decides whether the spec or the code is wrong.

## Decisions

### D1: The spec follows the merged code

Each text states what the code does today. Where a draft of an issue asks for something else, the draft stays out, as `clarify.md` states. The alternative is to change the code in the same change. That hides a change of behavior behind a change of text.

### D2: A connect by the server gets its own requirement

The requirement about the attempts covers an automatic attempt that fails at the read. A connect by the server is no attempt, and it has its own conditions for the end state. So the change adds the requirement "A connect by the server gets attempts after a failed read" and leaves the other one as it is. The report of a reload is also a requirement of its own, because it covers both a world that the reload adds and a world whose `autoconnect` it turns on.

### D3: The new tests run the built binary with the fake `op`

The new tests are in the files that hold the tests of the same thing: `crates/mu-cli/tests/secret_verb.rs`, `crates/mu-cli/tests/world_reload.rs` and, for the reload of the rules, `crates/mu-cli/tests/live_settings.rs`. The first two files use the fake `op` of the server tests in its mode `fail`.

Four test files link the fake into a folder and write the table `secrets.onepassword` of `server.toml`, each with its own copy of the code. `world_reload.rs` needs both too. So `crates/mu-cli/tests/support/mod.rs` gets one function for the link and one for the table, and the copies go away. The alternative is one more copy of each.

A test that expects the state `reconnecting` sets `reconnect.initial = 600` and `reconnect.max = 600`. The next attempt then starts at least 10 minutes later, so it cannot change the state before the test reads it.

### D4: What enforces the rules, and the telemetry

Tests enforce each requirement, and `tasks.md` names them. The change adds no entry point, no exit point and no seam, so it adds no span and no metric. No format of stored data changes, so there is no migration.

## Risks / Trade-offs

- [Another change edits the same requirement before the archive] → The archive compares the requirement with the main spec, and a merge of the newest `main` shows the conflict. Task 3.1 does this merge and the comparison.

## Requirement map

| Requirement | Decision |
|---|---|
| An error of a secret names the reference | D1, D3 |
| A pattern of the list that is off stays off | D1 |
| A bad name is reported once | D1 |
| The telnet framer asks the game for a new character set | D1 |
| The waits after a failed read of the secret | D1 |
| A quit pattern that fails counts as no match | D1 |
| A connect by the server gets attempts after a failed read | D1, D2 |
| A server whose watcher cannot start runs on | D1 |
| A reload reports a world whose secret it cannot read | D1, D2, D3 |

## Reuse

- The fake `op`: `crates/mu-server/tests/support/fake_op.py`.
- The shared functions `fake_op` and `op_table`: move from `crates/mu-cli/tests/secret_verb.rs`, `crates/mu-cli/tests/connection.rs`, `crates/mu-cli/tests/world_rename.rs` and `crates/mu-cli/tests/world_edit.rs` to `crates/mu-cli/tests/support/mod.rs`.
- The test of `mu secret check`: follows `an_error_of_op` in `crates/mu-cli/tests/secret_verb.rs`.
- The test of the reload of the rules: follows `a_rule_change_during_a_capture` in `crates/mu-cli/tests/live_settings.rs`.
- The tests of the reload: follow `a_new_world_that_cannot_connect_is_told` in `crates/mu-cli/tests/world_reload.rs`.

## Invariants

- I1: The error of a failed read of `op` holds the reference one time, whatever the text of `op` repeats. Enforced: `crates/mu-server/src/secrets/onepassword.rs`. Test: `a_failure_that_repeats_the_reference_two_times`.
- I2: The framer has at most one open request. Enforced: `crates/mu-core/src/framer.rs`. Test: `at_most_one_request_is_open`.
- I3: The script error of a bad name holds at most 64 bytes of the name. Enforced: `crates/mu-core/src/rules.rs`. Test: `a_bad_name_at_the_limit_stays_whole`.

## Not covered

- An error of a connect that does not name the secret reference. The code names it, and the follow-up issue #613 stays open for a change.
- A game that never answers a `CHARSET` request. The request stays open with no time limit, and the follow-up issue #515 stays open.
- A game that gives no answer to a closed `CHARSET` request, and then rejects the next one. The framer takes the rejection for the late answer. So it gives no message, and the next request stays open. This also belongs to #515.
- A test of a failed read of the secret after a restore, an add or a rename. Each one connects the world with the same function as the start of the server, which has the tests.
- A test of a reload of a world with `reconnect.mode = "off"` whose store cannot be reached. The line then promises no other try. The test of the start with `off` covers the decision about the attempts.
- A directory that another user can write only after the start of the server. The code looks at the directories one time, at the start.
