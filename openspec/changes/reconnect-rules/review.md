---
verdict: changes-requested
phase: plan
reviewed_at: 2026-12-21T15:08:57+00:00
head: 0996034705a13fefe85de36e4a1bf0978a592103
round: 1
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
| R-1 | plan-approach | blocker | in-change | The spec applies each person-only cause to the 1Password token, but no decision checks the token for a line break or one to four stars, nor a Keychain token for an empty value. `op` then fails as `Store`, and the world retries. | specs/world-connection/spec.md > Requirement: A reconnect stops when the secret is gone — "The same causes count for the token of 1Password." | Say in D1 that `token` also runs `check_new_password` on the value and gives `Empty`, `LineBreak` or `Unmaskable`, with a case in task 2.1. Or narrow the sentence of the spec to a token that is missing, not Unicode or refused by the Keychain, or empty in a variable. |  | severity? should-fix 0.63 | unmet-requirement |
| R-2 | plan-approach | should-fix | in-change | The mitigation for the split of `connect` cites tests for a stop and a retire in `crates/mu-core/tests/connection.rs`. That file has none: they are in `crates/mu-core/tests/portal.rs`, so the named file passes with those checks broken. | design.md > Risks / Trade-offs — "The tests of `crates/mu-core/tests/connection.rs` for a stop, a retire and a replace stay and must pass with no edit." | Cite `crates/mu-core/tests/portal.rs` for the stop and the retire, and both files for the replace. |  |  | false-test |
| R-3 | plan-edges | should-fix | in-change | No planned test shows that a failed connect, a drop or a Connect call starts the count n of failed reads again: in each scenario the failed read after a connect is the first failed read, so n is 1 with or without the reset. | specs/world-connection/spec.md > Requirement: The waits after a failed read of the secret — "A drop, a failed connect and a `Connect` call that starts a connect SHALL start `n` again." | In a_failed_read_after_failed_connects of crates/mu-core/tests/connection.rs (task 2.2), let 3 reads fail before the refused connects, and assert that the wait after the next failed read is at most 1.05 seconds. Add the same assertion after a Connect call that starts a connect. State the earlier failed reads in the GIVEN of the scenario. |  |  | false-test |
| R-4 | plan-edges | should-fix | in-change | The planned values 119.4, 119.6 and 600 seconds do not test the rounding of minutes: a text that cuts the minutes down gives the same three texts, and also a number from 10 to 12 for the sixth read. | specs/world-connection/spec.md > Requirement: The event of a failed read names the next attempt — "Both SHALL be rounded to the nearest number." | Add 149 seconds with `2 min` and 151 seconds with `3 min` to the scenario and to the unit test the_text_of_a_wait of task 2.2. |  |  | false-test |
| R-5 | plan-edges | should-fix | in-change | No planned test shows that a later line leaves the 10 seconds as they are, or that a second quit command starts them again: the scenario with `look` closes the connection at once, so a build in which each line extends the time passes. | specs/world-connection/spec.md > Requirement: A close after a quit command is a wish of the player — "A later line SHALL NOT change the 10 seconds, unless it is a quit command too." | Add two cases on the paused clock to a_line_after_the_quit_command of task 3.1: QUIT at 0 s, look at 6 s and a close at 12 s gives reconnecting, and QUIT at 0 s, QUIT at 6 s and a close at 12 s gives disconnected. |  |  | false-test |
| R-6 | plan-edges | should-fix | in-change | No planned test shows that a value of secret_factor or secret_max from a layer file reaches the waits: the range test reads only the exit status, and the other tests use the defaults or a policy made by hand. A resolver that never calls with_secret passes them all. | specs/world-connection/spec.md > Requirement: The waits after a failed read of the secret — "with the values of the table `reconnect`" | Add to task 1.1 a test in crates/mu-core/tests/world_config.rs that resolves a game file with secret_factor = 3 and secret_max = 50, and asserts that secret_wait of the resolved Backoff gives 1, 3, 9, 27 and 50 seconds with no extra time. |  |  | false-test |
| R-7 | plan-edges | suggestion | in-change | A quit command whose write hangs ends after WRITE_TIMEOUT, which is also 10 seconds. The mark comes before the write, so in real time the drop comes just after the limit and the world reconnects, against the sentence of D7. The paused clock gives exactly 10 seconds and hides it. | design.md > D7: The session marks a quit command before the write — "So a quit whose write fails counts too." | Say in D8 that a write of the quit command that times out counts too, for example by a mark that down reads as still in its write, or list the case under Not covered. |  | severity? should-fix 0.70 |  |
| R-8 | plan-edges | suggestion | in-change | D2 says what a retire, a stop of the server and a new configuration with reconnect.mode = "off" do during a read, and no planned test sends one of them to the new state Reading. The waiting and the connecting state have such tests. | design.md > D2: The read of an automatic attempt is a state of the connection — "`Disconnect`, a retire and the stop of the server go through `down`, which drops the future." | Add to task 2.3 the tests a_removed_world_during_a_read, a_stop_during_a_read and reconnect_off_during_a_read, each with a store that never ends the second read, and assert that the store sees the end of its read with no move of the clock. |  |  |  |
| R-9 | plan-edges | suggestion | in-change | I4 names player_names.rs as its enforcement point, but the session decides if the line goes out. A script error that is recorded before the write holds the line while a failing journal is tried again, and drops it when the tries end. | design.md > Invariants — "I4: An error of the quit pattern never holds the line. Enforced: `crates/mu-core/src/player_names.rs`." | Say in D7 that the session writes the line first and records the script error of the pattern after it, and name crates/mu-core/src/session.rs as the enforcement point of I4. |  |  |  |
| R-10 | plan-edges | suggestion | in-change | The bound of the waits after a failed read holds over all values of initial, secret_factor, secret_max and n, and the planned tests take a few points. No point has secret_factor = 1, and the test of the largest values has no lower bound. | design.md > Invariants — "I2: No wait after a failed read is more than 1.2 times `secret_max`, and no count makes the wait panic." | Add a proptest beside extra_time_reaches_its_cap in crates/mu-core/src/world/mod.rs, over the full ranges with 1 and u32::MAX as fixed values of n, that compares secret_wait with a base computed in u128 from below and from above. |  |  |  |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 0996034705a13fefe85de36e4a1bf0978a592103 | 7430d5c1fc22cdc609c506ce6763ba3bb24345968c47e7ccf787da4bfd283737 | 37aea1d92eb7 | changes-requested | 10 | 0 | 0 | 0 |  |

## Judge

judge: 20 questions, 0.001 USD

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.

## Verification runs

None.

## Dropped

None.

## Lens notes

- plan-approach: The intent map holds the seven change items of What Changes. The bullets under What you notice and Not in this change describe results and limits of those items, so they have no entry of their own.
- plan-approach: D4 says that a file with `reconnect.initial = 900` loads today. That is so only when the merged `reconnect.max` is at least 900, because `check_first_wait` refuses it with the default cap of 60. The decision itself holds.
- plan-edges: I1: Only an error whose needs_person is true ends the reconnect before the limit \| enforced at SecretError::needs_person and the end of a failed read in crates/mu-core/src/session.rs \| boundary test each_cause_that_a_person_must_repair_stops, a_store_that_fails_for_a_moment
- plan-edges: I2: No wait after a failed read is more than 1.2 times secret_max, and no count panics \| enforced at Exponential::wait in crates/mu-core/src/world/mod.rs \| boundary test the_largest_secret_waits
- plan-edges: I3: A line that the server sends on its own never keeps a world down \| enforced at the case Command::Send of crates/mu-core/src/session.rs \| boundary test an_anti_idle_quit_reconnects
- plan-edges: I4: An error of the quit pattern never holds the line \| enforced at the order of the write and the record in crates/mu-core/src/session.rs, not in player_names.rs \| boundary test a_quit_pattern_over_the_limit, with a journal that works
- plan-edges: I5: Failed reads and failed connects together never pass reconnect.attempts \| enforced at Backoff::stops \| boundary test the_last_attempt_is_a_failed_read, failed_reads_and_connects_share_the_limit
- plan-edges: I6: A failure of the other kind always starts the count of a kind at one \| enforced at the kind and count of D3 \| boundary test for k a_failed_connect_after_failed_reads, for n none
- plan-edges: I7: A quit command counts for at most 10 seconds \| enforced at after_drop \| boundary test the_edge_of_the_quit_time, at 10 and 11 seconds
- plan-edges: I8: An old quit never counts on a new connection \| enforced at the new Live of each connection \| boundary test a_quit_on_an_earlier_connection
- plan-edges: I9: secret_factor is always from 1 to 10 and secret_max from 1 to 86400 \| enforced at crates/mu-core/src/world/check.rs \| boundary test edges_of_each_range
- plan-edges: I10: An empty quit_pattern never becomes a pattern that matches each line \| enforced at crates/mu-core/src/world/resolve.rs \| boundary test an_empty_quit_pattern
- plan-edges: I11: A failed Connect during a read never changes the running attempt \| enforced at the case Command::Connect \| boundary test connect_during_a_read_with_a_store_that_fails
- plan-edges: No enforcement script exists for this change. Each enforcement point is Rust code, so no probe ran.
- plan-fit: Reuse rows checked: Exponential, MatchGuard, guarded_captures, crate-level rules::compile(text) exist and fit. Wait-time text helper is justified in D5 (no existing formatter in mu-core).

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/world-connection/spec.md","Requirement: A reconnect stops when the secret is gone"],"The same causes count for the token of 1Password."] |  |  |  |  | severity? should-fix 0.63 | The spec applies each person-only cause to the 1Password token, but no decision checks the token for a line break or one to four stars, nor a Keychain token for an empty value. `op` then fails as `Store`, and the world retries. |
| R-2 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","Risks / Trade-offs"],"The tests of `crates/mu-core/tests/connection.rs` for a stop, a retire and a replace stay and must pass with no edit."] |  |  |  |  |  | The mitigation for the split of `connect` cites tests for a stop and a retire in `crates/mu-core/tests/connection.rs`. That file has none: they are in `crates/mu-core/tests/portal.rs`, so the named file passes with those checks broken. |
| R-3 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/world-connection/spec.md","Requirement: The waits after a failed read of the secret"],"A drop, a failed connect and a `Connect` call that starts a connect SHALL start `n` again."] |  |  |  |  |  | No planned test shows that a failed connect, a drop or a Connect call starts the count n of failed reads again: in each scenario the failed read after a connect is the first failed read, so n is 1 with or without the reset. |
| R-4 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/world-connection/spec.md","Requirement: The event of a failed read names the next attempt"],"Both SHALL be rounded to the nearest number."] |  |  |  |  |  | The planned values 119.4, 119.6 and 600 seconds do not test the rounding of minutes: a text that cuts the minutes down gives the same three texts, and also a number from 10 to 12 for the sixth read. |
| R-5 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/world-connection/spec.md","Requirement: A close after a quit command is a wish of the player"],"A later line SHALL NOT change the 10 seconds, unless it is a quit command too."] |  |  |  |  |  | No planned test shows that a later line leaves the 10 seconds as they are, or that a second quit command starts them again: the scenario with `look` closes the connection at once, so a build in which each line extends the time passes. |
| R-6 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/world-connection/spec.md","Requirement: The waits after a failed read of the secret"],"with the values of the table `reconnect`"] |  |  |  |  |  | No planned test shows that a value of secret_factor or secret_max from a layer file reaches the waits: the range test reads only the exit status, and the other tests use the defaults or a policy made by hand. A resolver that never calls with_secret passes them all. |
| R-7 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D7: The session marks a quit command before the write"],"So a quit whose write fails counts too."] |  |  |  |  | severity? should-fix 0.70 | A quit command whose write hangs ends after WRITE_TIMEOUT, which is also 10 seconds. The mark comes before the write, so in real time the drop comes just after the limit and the world reconnects, against the sentence of D7. The paused clock gives exactly 10 seconds and hides it. |
| R-8 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D2: The read of an automatic attempt is a state of the connection"],"`Disconnect`, a retire and the stop of the server go through `down`, which drops the future."] |  |  |  |  |  | D2 says what a retire, a stop of the server and a new configuration with reconnect.mode = "off" do during a read, and no planned test sends one of them to the new state Reading. The waiting and the connecting state have such tests. |
| R-9 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Invariants"],"I4: An error of the quit pattern never holds the line. Enforced: `crates/mu-core/src/player_names.rs`."] |  |  |  |  |  | I4 names player_names.rs as its enforcement point, but the session decides if the line goes out. A script error that is recorded before the write holds the line while a failing journal is tried again, and drops it when the tries end. |
| R-10 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Invariants"],"I2: No wait after a failed read is more than 1.2 times `secret_max`, and no count makes the wait panic."] |  |  |  |  |  | The bound of the waits after a failed read holds over all values of initial, secret_factor, secret_max and n, and the planned tests take a few points. No point has secret_factor = 1, and the test of the largest values has no lower bound. |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/reconnect-rules/.openspec.yaml | 3739c60cc5c635bca877d78a4a35a1035e074a45 |  |
| openspec/changes/reconnect-rules/clarify.md | d63470369a0c70d12dca659b036543fb41ed7c36 |  |
| openspec/changes/reconnect-rules/design.md | e96decfc380eec450fe6dd4346f4ca37cfb3d535 |  |
| openspec/changes/reconnect-rules/explore.md | c5d30ccbf2ed2a18575adbca00a0a51de9900cca |  |
| openspec/changes/reconnect-rules/proposal.md | d9c6e3aed7282e51622e71727567278502e75e8a |  |
| openspec/changes/reconnect-rules/specs/world-config/spec.md | 79597fa64ba3079b2ea223758ae90934f6d752fe |  |
| openspec/changes/reconnect-rules/specs/world-connection/spec.md | 4f07a5f5712d1b5f9d088a94d96d2fdd1c0a3ae4 |  |
| openspec/changes/reconnect-rules/tasks.md | sha256:5187e3c9551ff6d778f2cc2ac22298078b2147597eb8f6fd8cd102d81e991b36 |  |
