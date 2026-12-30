# Design

## Context

See `proposal.md` for the reason. The code of each corrected text is merged. Sean approved each new text by its number before this design, so the delta specs hold no open choice.

## Goals / Non-Goals

**Goals:**

- Each corrected text states what the merged code does.
- Each new scenario has a test that can fail.

**Non-Goals:**

- A change to a file under `crates/` other than a test or a comment of a test.
- A pass over scenarios that the issue does not name.

## Decisions

### D1: The merged code decides each text

Some proposed texts of the follow-up issues say more than the code does. The text for `mu config show` names the tables `seen` and `time-dividers` only, because `field_value` gives a default only for them. A link to nothing under `scripts` stays ignored, because the walk of the snapshot does so today. The older rule for an entry that cannot be read says that it does not cover such a link, so the two rules do not contradict each other.

The new requirement states the rule for a name again, although the requirement "A script is a file in the directory of its layer" has it for a file. A reader needs only the requirement and its scenarios.

Rejected: the text of the issue with a change of the code. An error for a link to nothing in the place of a layer directory is new behavior, and it would hold every world.

### D2: Two requirements of journal-backup get a new name

OpenSpec refuses a MODIFIED requirement that drops a scenario title, and four titles change. So the delta removes the two requirements that hold them and adds them under a new name. The other scenarios of the two requirements move without a change.

Rejected: the old titles with new text. They are the texts that the issue corrects.

### D3: A small test at the binary for the links

The unit test of the snapshot covers a link with the name of a lock file and one with the name of a Lua file. No test covers a link in the place of a layer directory, and none reads the output of `mu world list`. Two tests in `world_config.rs` run the binary for the three scenarios.

### D4: One test at the binary decides the restart scenario

The scenario of a restart during a password read spans two servers. The fake `op` holds the read of the password open in its mode `wait`, so a test of the binary can restart the server at that moment. The test then lets the new server read the password, and checks that the game gets a connection. The test of the host, which checks only the record, stays.

### D5: A reply with one of the two tables gets a test case

The requirement holds for each table alone. The test of today uses a reply with no table. A second test uses a reply that holds `seen` and not `time-dividers`.

## Risks / Trade-offs

- [The two renamed requirements move to the end of the spec] → The order of requirements has no meaning, and the names are close to the old ones.
- [Another change edits `world-rename` at the same time] → That change edits another requirement and merges first. This branch merges `origin/main` before its last push.

## Requirement map

| Requirement | Decision |
|---|---|
| mu config show prints the defaults of a table that the server does not send | D1, D5 |
| A link to nothing under scripts counts by its name | D1, D3 |
| Each character file makes one world | D1, D3 |
| A restored journal has the identity of its backup | D2 |
| A restore refuses a backup that fails its check | D2 |
| A restore reads a backup of the version 1 | D1 |
| A failed step undoes the steps before it | D1 |
| A restart brings the worlds back | D1, D4 |

The requirement "The tables and arrays of a layer" only gets a new name. Review alone enforces a name.

## Reuse

- The two tests of the links follow the test of a broken link in `crates/mu-cli/tests/world_config.rs`.
- The test of the restart follows the test of a read at the start in `crates/mu-cli/tests/connection.rs`, with the fake `op` of `crates/mu-server/tests/support/fake_op.py`.
- The test of a reply with one table follows the test beside it in `crates/mu-cli/src/config_verb.rs`.

## Invariants

- I1: A field of the tables `seen` and `time-dividers` prints its default when the reply holds no such table. Enforced: `crates/mu-cli/src/config_verb.rs`. Test: `tables_that_an_older_server_does_not_send_have_their_defaults`.
- I2: A link to nothing under `scripts` is an error only with the name of a Lua file. Enforced: `crates/mu-core/src/world/snapshot.rs`. Test: `a_link_to_nothing_under_scripts_counts_by_its_name`.
- I3: A restore gives a world the id that the backup holds. Enforced: `crates/mu-core/src/journal/file.rs`. Test: `a_restored_world_keeps_its_key`.
- I4: The error of an undo names a world that is out of the server. Enforced: `crates/mu-server/src/store/rename.rs`. Test: `an_undo_that_cannot_add_the_world_again`.
- I5: The record of a restart holds a world as up while the server connects it by itself. Enforced: `crates/mu-server/src/control.rs`. Test: `a_world_that_the_server_connects_soon_records_up`.

## Not covered

- A setting other than the two tables that an older server does not send: the command prints an empty value or `false`. The code cannot tell such a value from one that the server sent.
- The path `scripts` itself as a link to nothing: it is an entry that cannot be read, and the requirement "Each character file makes one world" makes it an error.
- A link to nothing at `server.toml`, at `clients` or under `clients`: `mu world list` ignores it too, and the requirement "Each character file makes one world" does not say so.
- A link under `scripts` that the server cannot follow for another reason, such as a target with no read permission: `mu` ignores it by its name too. The requirement speaks only of a path that does not exist.
- The rule of `--force`: it reads only the state of a world at that moment. A world whose password the server still reads is disconnected, so it does not refuse a stop or a restart.
- A silent upload of a restore: the server has no time limit for it, and a limit is new behavior.
- A world whose connect in a running reload did not start yet, because the reload still connects another world: a restart records it as disconnected, so it stays down. This is a defect of the code, and #1115 holds it.
- A disconnect that the user asks for while the server reads the password: the world then counts as disconnected. The first sentence of the requirement covers it, and the test `a_disconnected_world_is_not_to_connect` holds it.
- A restart while the worlds are found after a restore: the record leaves out each disconnected world, which then follows its `autoconnect`. The requirement "A restart keeps the wait only while the journal is empty" of `journal-backup` states the rule for a server that waits.
