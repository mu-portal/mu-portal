---
verdict: approve
phase: plan
reviewed_at: 2026-12-21T15:25:14+00:00
head: 4db26dae09c10666c9c50c0bb810ce142cc1fe05
round: 2
next_id: 11
lenses:
  spec-lint: ok
  plan-approach: ok
  plan-fit: ok
  plan-edges: ok
  verify: not-applicable
  second-opinion: not-applicable
---
# Review

## Questions

None.

## Intent

| item | source | requirements |
|---|---|---|
| #612: a short network fault stops the automatic reconnect of a world for good, because one read of the password failed and the server makes no more attempts | goal | A failed read of the secret gets more attempts; A world reconnects after a drop |
| #617: a player leaves a game with the command of the game, the game closes the connection, and the server connects the world again at once | goal | A close after a quit command is a wish of the player; A world reconnects after a drop |
| How the server tells a secret that is gone or refused from a store that it cannot reach for a moment | goal | A reconnect stops when the secret is gone; A failed read of the secret gets more attempts |
| What it does with a failure that it cannot classify | goal | A failed read of the secret gets more attempts |
| How many more attempts it makes | goal | A failed read of the secret gets more attempts; The waits after a failed read of the secret |
| What the player sees | goal | The event of a failed read names the next attempt; A failed read of the secret gets more attempts |
| How it knows that a close follows the wish of the player | goal | A close after a quit command is a wish of the player; The quit pattern is a regex; Each built-in type sets a quit pattern |
| How much time can pass between the command and the close | goal | A close after a quit command is a wish of the player |
| The rule for a command that a script or an alias sends | goal | A close after a quit command is a wish of the player |
| A failed read of the password at an automatic attempt no longer ends the reconnect, unless `mu` itself knows that only a person can repair it. | what-changes | A failed read of the secret gets more attempts; A reconnect stops when the secret is gone; A world reconnects after a drop |
| A failed read counts as one failed attempt, beside the failed connects, and `reconnect.attempts` limits both together. | what-changes | A failed read of the secret gets more attempts |
| After a failed read the waits grow faster and longer than after a failed connect. Two new fields set them: `reconnect.secret_factor` and `reconnect.secret_max`. The step that failed last decides which waits apply. | what-changes | The waits after a failed read of the secret; The wait before each attempt grows; The tables and arrays of a layer; Each value is in its range; The connection fields have defaults |
| The disconnect line of a failed read names the secret reference, the cause and the time to the next attempt. | what-changes | The event of a failed read names the next attempt |
| `Disconnect` and `Connect` act at once while an automatic attempt reads the password. | what-changes | A command ends a read of the secret at a reconnect |
| A close by the game, or a lost connection, in the 10 seconds after a quit command is a wish of the player, so the world stays down. The new field `quit_pattern`, a regex, says which line is a quit command. Each built-in type sets `(?i)^quit$`. | what-changes | A close after a quit command is a wish of the player; A quit pattern that fails counts as no match; The quit pattern is a regex; Each built-in type sets a quit pattern; Built-in types set only quirks and line rules |
| **BREAKING**: a world of a built-in type no longer connects again after `QUIT`. To get the old behavior, set `quit_pattern = ""` in the game file. | what-changes | Each built-in type sets a quit pattern; The quit pattern is a regex; A world reconnects after a drop |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 0996034705a13fefe85de36e4a1bf0978a592103 | 7430d5c1fc22cdc609c506ce6763ba3bb24345968c47e7ccf787da4bfd283737 | 37aea1d92eb7 | changes-requested | 10 | 0 | 0 | 0 |  |
| 2 | plan | check | 4db26dae09c10666c9c50c0bb810ce142cc1fe05 | 5a15f5b55b66c41a98f915505b6db3ca22f4fce0daa981d8f3e180b3726136e5 | a69c8f066f31 | approve | 0 | 0 | 0 | 0 |  |

## Judge

judge: 0 questions, 0.000 USD

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.

## Verification runs

None.

## Dropped

None.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/world-connection/spec.md","Requirement: A reconnect stops when the secret is gone"],"The same causes count for the token of 1Password."] | fixed | 4db26dae09c10666c9c50c0bb810ce142cc1fe05 | 1 |  | severity? should-fix 0.63 | The spec applies each person-only cause to the 1Password token, but no decision checks the token for a line break or one to four stars, nor a Keychain token for an empty value. `op` then fails as `Store`, and the world retries. |
| R-2 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","Risks / Trade-offs"],"The tests of `crates/mu-core/tests/connection.rs` for a stop, a retire and a replace stay and must pass with no edit."] | fixed | 4db26dae09c10666c9c50c0bb810ce142cc1fe05 | 1 |  |  | The mitigation for the split of `connect` cites tests for a stop and a retire in `crates/mu-core/tests/connection.rs`. That file has none: they are in `crates/mu-core/tests/portal.rs`, so the named file passes with those checks broken. |
| R-3 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/world-connection/spec.md","Requirement: The waits after a failed read of the secret"],"A drop, a failed connect and a `Connect` call that starts a connect SHALL start `n` again."] | fixed | 4db26dae09c10666c9c50c0bb810ce142cc1fe05 | 1 |  |  | No planned test shows that a failed connect, a drop or a Connect call starts the count n of failed reads again: in each scenario the failed read after a connect is the first failed read, so n is 1 with or without the reset. |
| R-4 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/world-connection/spec.md","Requirement: The event of a failed read names the next attempt"],"Both SHALL be rounded to the nearest number."] | fixed | 4db26dae09c10666c9c50c0bb810ce142cc1fe05 | 1 |  |  | The planned values 119.4, 119.6 and 600 seconds do not test the rounding of minutes: a text that cuts the minutes down gives the same three texts, and also a number from 10 to 12 for the sixth read. |
| R-5 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/world-connection/spec.md","Requirement: A close after a quit command is a wish of the player"],"A later line SHALL NOT change the 10 seconds, unless it is a quit command too."] | fixed | 4db26dae09c10666c9c50c0bb810ce142cc1fe05 | 1 |  |  | No planned test shows that a later line leaves the 10 seconds as they are, or that a second quit command starts them again: the scenario with `look` closes the connection at once, so a build in which each line extends the time passes. |
| R-6 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/world-connection/spec.md","Requirement: The waits after a failed read of the secret"],"with the values of the table `reconnect`"] | fixed | 4db26dae09c10666c9c50c0bb810ce142cc1fe05 | 1 |  |  | No planned test shows that a value of secret_factor or secret_max from a layer file reaches the waits: the range test reads only the exit status, and the other tests use the defaults or a policy made by hand. A resolver that never calls with_secret passes them all. |
| R-7 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D7: The session marks a quit command before the write"],"So a quit whose write fails counts too."] | fixed | 4db26dae09c10666c9c50c0bb810ce142cc1fe05 | 1 |  | severity? should-fix 0.70 | A quit command whose write hangs ends after WRITE_TIMEOUT, which is also 10 seconds. The mark comes before the write, so in real time the drop comes just after the limit and the world reconnects, against the sentence of D7. The paused clock gives exactly 10 seconds and hides it. |
| R-8 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D2: The read of an automatic attempt is a state of the connection"],"`Disconnect`, a retire and the stop of the server go through `down`, which drops the future."] | fixed | 4db26dae09c10666c9c50c0bb810ce142cc1fe05 | 1 |  |  | D2 says what a retire, a stop of the server and a new configuration with reconnect.mode = "off" do during a read, and no planned test sends one of them to the new state Reading. The waiting and the connecting state have such tests. |
| R-9 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Invariants"],"I4: An error of the quit pattern never holds the line. Enforced: `crates/mu-core/src/player_names.rs`."] | fixed | 4db26dae09c10666c9c50c0bb810ce142cc1fe05 | 1 |  |  | I4 names player_names.rs as its enforcement point, but the session decides if the line goes out. A script error that is recorded before the write holds the line while a failing journal is tried again, and drops it when the tries end. |
| R-10 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Invariants"],"I2: No wait after a failed read is more than 1.2 times `secret_max`, and no count makes the wait panic."] | fixed | 4db26dae09c10666c9c50c0bb810ce142cc1fe05 | 1 |  |  | The bound of the waits after a failed read holds over all values of initial, secret_factor, secret_max and n, and the planned tests take a few points. No point has secret_factor = 1, and the test of the largest values has no lower bound. |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/reconnect-rules/.openspec.yaml | 3739c60cc5c635bca877d78a4a35a1035e074a45 |  |
| openspec/changes/reconnect-rules/clarify.md | d63470369a0c70d12dca659b036543fb41ed7c36 |  |
| openspec/changes/reconnect-rules/design.md | 3839e1b70f16f1235e57ec6ee94a169ee216e787 |  |
| openspec/changes/reconnect-rules/explore.md | c5d30ccbf2ed2a18575adbca00a0a51de9900cca |  |
| openspec/changes/reconnect-rules/proposal.md | d9c6e3aed7282e51622e71727567278502e75e8a |  |
| openspec/changes/reconnect-rules/specs/world-config/spec.md | 79597fa64ba3079b2ea223758ae90934f6d752fe |  |
| openspec/changes/reconnect-rules/specs/world-connection/spec.md | c52f252cf34f4452302971d2c0b39c7a59071f8f |  |
| openspec/changes/reconnect-rules/tasks.md | sha256:183e9bbbbdd97c35212c1f6149d7f68c25050db293d7bd61c5c6cdcdccf9e41e |  |
