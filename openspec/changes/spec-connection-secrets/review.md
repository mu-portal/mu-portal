---
verdict: changes-requested
phase: plan
reviewed_at: 2026-12-30T13:50:40+00:00
head: e1ecc6b4a8a39ea75e99242cc2febaa581b7b7fa
round: 1
next_id: 13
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
| One OpenSpec change brings those requirements and scenarios in line with what `mu` does. The code decides what is true. Change no behavior. | goal | An error of a secret names the reference; A pattern of the list that is off stays off; A bad name is reported once; The telnet framer asks the game for a new character set; The waits after a failed read of the secret; A quit pattern that fails counts as no match; A connect by the server gets attempts after a failed read; A server whose watcher cannot start runs on; A reload reports a world whose secret it cannot read |
| The WHEN and the THEN of a scenario must be clear to the reader, and must not rely on facts that the reader has to hold in memory. | goal | An error of a secret names the reference; A pattern of the list that is off stays off; A bad name is reported once; The telnet framer asks the game for a new character set; The waits after a failed read of the secret; A quit pattern that fails counts as no match; A connect by the server gets attempts after a failed read; A server whose watcher cannot start runs on; A reload reports a world whose secret it cannot read |
| #613: the error of a failed 1Password read holds `…` where the text of `op` repeats the secret reference. | what-changes | An error of a secret names the reference |
| #520: a reload that changes `names.who` turns each pattern of the player list on. A reload that changes `quit_pattern` turns the quit pattern on. | what-changes | A pattern of the list that is off stays off; A quit pattern that fails counts as no match |
| #729: a connect that the server makes by itself gets the attempts of a reconnect after a failed read of the secret. It also starts the count of the waits again. A reload reports such a failed read. | what-changes | A connect by the server gets attempts after a failed read; The waits after a failed read of the secret; A reload reports a world whose secret it cannot read |
| #515: the message of a refused character set says that mu still uses the set. A late answer to a closed request gives no message. | what-changes | The telnet framer asks the game for a new character set |
| #394: the watcher of the scripts does not start if another user can write the configuration directory or its `scripts/`. | what-changes | A server whose watcher cannot start runs on |
| #465: the script error of a bad stream name holds at most the first 64 bytes of the name. | what-changes | A bad name is reported once |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-1 | plan-edges | blocker | in-change | D3 sets reconnect.initial = 3600 and no reconnect.max. The default max is 60, and the configuration check refuses an initial that is greater than max. The reload then refuses the world, so no planned test reaches `added`, exit status 0 or `reconnecting`. The reason in D3 is also wrong: secret_max defaults to 600, so the wait is 10 minutes and not an hour. | design.md > D3: The new tests run the built binary with the fake `op` — "A test that expects the state `reconnecting` sets `reconnect.initial = 3600`." | In D3, set `initial = 600` and `max = 600` in the table `reconnect`, as `lines_after` in crates/mu-cli/tests/world_reload.rs does, and say that the next attempt starts 10 minutes later. Name both values in task 2.3. |  |  | false-test |
| R-2 | plan-edges | blocker | in-change | The changed requirement says that a rule gives no second bad-name event until the world connects again. A reload that changes the line rules also clears the reported errors, so the next bad name gives a second event on the same connection. No scenario holds this input, and Not covered does not list it. | specs/line-rules/spec.md > Requirement: A bad name is reported once — "It SHALL record no other bad-name event for that rule until the world connects again." | Change the sentence to `until the world connects again or a reload changes the line rules of the world`, with the yes of the operator that K3 asks for. Add a scenario with a reload that changes another rule, and a session test for it in crates/mu-core/tests, and name both in task 1.6. |  | scope? beyond-scope 0.67; severity? should-fix 0.61 | unmet-requirement |
| R-3 | plan-fit | blocker | in-change | The new reload tests need a `server.toml` with a 1Password service account. The design shares only `fake_op`, so `world_reload.rs` gets another copy of the `[secrets.onepassword]` block that several test files already write. | specs/world-sessions/spec.md > Scenario: A new world whose store cannot be reached — "**GIVEN** a running server with a service account of 1Password, and a fake `op`" | In D3, `## Reuse` and task 2.1, also move the text of this block into a helper of `support/mod.rs` that takes the `op` path and extra lines. Call it from the new tests and from the existing copies. |  | severity? suggestion 0.63 | drift |
| R-4 | plan-approach | should-fix | in-change | D3 sets only `reconnect.initial = 3600`. The default `reconnect.max` is 60, and the configuration refuses a world whose `initial` is greater than `max`, so the two new reload tests fail with the behavior intact. With a higher `max`, the wait is still not an hour, because the default `secret_max` caps it at 600 seconds. | design.md > D3: The new tests run the built binary with the fake `op` — "The next attempt then starts an hour later, so it cannot change the state before the test reads it." | In D3, set `initial = 600` and `max = 600` in the table `reconnect`, as `lines_after` in `world_reload.rs` does, and say that the next attempt starts at least 10 minutes later. |  |  | false-test |
| R-5 | plan-approach,plan-edges | should-fix | in-change | pap-2: The new requirement lists the connects that the server makes by itself as the start, a restore and a reload. In the code, an add and a rename of a world with `autoconnect` also connect it as the server and get the same attempts, so the list does not match what `mu` does.; ped-6: The new requirement names a connect after a restore, but each scenario starts a server. The existing release tests cover a connect that works and a read that hangs, and none covers a failed read of the secret after a restore. | specs/world-connection/spec.md > Requirement: A connect by the server gets attempts after a failed read — "The server connects a world by itself at its start, after a restore, and at a reload that adds it or turns `autoconnect`" | pap-2: Add the add and the rename of a world with `autoconnect` to the first sentence of the requirement.; ped-6: Add a scenario and a test in crates/mu-core/tests/connection.rs that releases a held portal whose store cannot be reached, and expects `reconnecting`. Or list the case under Not covered with the shared path as the reason. |  |  | next-change |
| R-6 | plan-edges | should-fix | in-change | Task 1.2 proves `A pattern over the limit of steps` with a_quit_pattern_over_the_limit alone. That test counts the script errors and does not check that the game gets the first line before the journal gets the error. The test that decides the order exists, but the task does not name it and its filter does not run it. | specs/world-connection/spec.md > Scenario: A pattern over the limit of steps — "**THEN** the game gets both lines, the first one before the journal gets the script error" | Name `the_error_of_a_quit_pattern_follows_the_write` in task 1.2 for this scenario, and add it to the `-E` filter of the task. |  |  | false-test |
| R-7 | plan-edges | should-fix | in-change | The limit of 64 bytes has no test at 64 or 65 bytes. The one named test cuts at 63 bytes, because a letter of 2 bytes crosses the limit. It passes with a limit of 63 too. No test shows that a bad name of exactly 64 bytes stays whole with no `…`. | specs/line-rules/spec.md > Requirement: A bad name is reported once — "The event SHALL hold at most the first 64 bytes of the name, and `…` in place of the rest." | Add to task 1.6 a test in crates/mu-core/src/rules.rs with bad names of one-byte letters: a name of 64 bytes shows whole with no `…`, and a name of 65 bytes shows its first 64 bytes and `…`. Add its name to the filter. List the limit as an invariant in design.md. |  |  | false-test |
| R-8 | plan-fit | should-fix | in-change | D3 and task 2.1 collapse three `fake_op` functions, but `world_edit.rs` holds two more inline copies of the same body (symlink of `fake_op.py`, then write `op-state.json`). They stay beside the new shared helper. | design.md > D3: The new tests run the built binary with the fake `op` — "Three test files hold the same function `fake_op`, which links the fake into a folder." | Add `a_world_of_the_game_server` and `keep_a_1password_item_of_the_user` of `world_edit.rs` to the copies that D3, `## Reuse` and task 2.1 replace with `support::fake_op`, and add `--test world_edit` to the check of task 2.1. |  |  | drift |
| R-9 | plan-approach | suggestion | in-change | The mitigation of the only risk relies on a comparison with the main spec and a merge of the newest `main`, and no task does either. | design.md > Risks / Trade-offs — "a merge of the newest `main` shows the conflict" | Add to task 3.1 a merge of the newest `main` and a comparison of each MODIFIED requirement with its main spec. |  |  |  |
| R-10 | plan-edges | suggestion | in-change | I1 holds `whatever the text of op repeats`, but its unit test and the planned binary test each repeat the reference one time. A replacement of only the first match passes both. | design.md > Invariants — "The error of a failed read of `op` holds the reference one time, whatever the text of `op` repeats." | Add a proptest in crates/mu-server/src/secrets/onepassword.rs, as crates/mu-server/src/watch.rs has: for 0 to 4 copies of the reference between random texts, the error holds the reference exactly one time. |  |  |  |
| R-11 | plan-edges | suggestion | in-change | No scenario reloads a world with `reconnect.mode = "off"` whose store cannot be reached. The line must then not promise another try. Only the missing variable tests a line with no promise, and that is the other cause. | specs/world-sessions/spec.md > Requirement: A reload reports a world whose secret it cannot read — "IF the world gets more attempts, THEN the line SHALL end with `, and the server tries again`." | Add the case to task 2.3 as a scenario and a test in crates/mu-cli/tests/world_reload.rs: no `the server tries again`, exit status 0 and the state `disconnected`. Or list it under Not covered. |  |  |  |
| R-12 | plan-edges | suggestion | in-change | A game can leave a closed request with no answer and then reject the next one. The framer takes that `REJECTED` as the late answer, gives no message and keeps the next request open, so later sets are not sent. Not covered names only a request that the game never answers, and not this lost rejection of an answered one. | specs/telnet-protocol/spec.md > Requirement: The telnet framer asks the game for a new character set — "A rejection SHALL keep the set and give one `telnet` message, which says that mu still uses the set unless a newer set w" | Extend the item about `CHARSET` in Not covered: after a closed request with no answer, a rejection of the next request gives no message, and that request stays open. |  | severity? should-fix 0.60 |  |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | e1ecc6b4a8a39ea75e99242cc2febaa581b7b7fa | 1198dfa5ac41829966ef6fd5d467e701dd0736608170901ee2238f637bbcf8cf | deea8c8115f8 | changes-requested | 12 | 0 | 0 | 0 |  |

## Judge

judge: 24 questions, 0.001 USD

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

- plan-approach: The text of issue #1110 is not in the repository, so the list of its places was judged from the goal and from What Changes of the proposal.
- plan-approach: Apart from pap-2, each changed statement of the nine requirements was read against the code at head and matches it.
- plan-edges: I1: The error of a failed read of `op` holds the reference one time. \| enforced at crates/mu-server/src/secrets/onepassword.rs `failure` \| boundary test a_failure_names_the_reference_one_time_and_keeps_the_cause (one repeat only, see ped-5)
- plan-edges: I2: The framer has at most one open CHARSET request. \| enforced at crates/mu-core/src/framer.rs `request_charset` \| boundary test at_most_one_request_is_open, a property test from 0 to 31 steps
- plan-edges: I3: A bad-name error holds at most the first 64 bytes of the name. \| enforced at crates/mu-core/src/rules.rs with `pattern::cut` \| boundary test none at 64 or 65 bytes, see ped-4
- plan-edges: I4: A rule gives one bad-name event until the world connects again. \| enforced at crates/mu-config/src/pattern.rs `report` \| boundary test two_bad_names; a reload of the rules breaks the sentence, see ped-2
- plan-edges: I5: The watcher never starts on a directory that the group, others or a third user can write. \| enforced at crates/mu-server/src/watch.rs `refusal` \| boundary test the_directories_that_the_watcher_refuses, with 0755, 0775, 0757 and three owners
- plan-edges: I6: A connect by the server never counts as an attempt. \| enforced at crates/mu-core/src/session.rs `connect` \| boundary test the_first_read_of_the_start_is_no_attempt
- plan-edges: I7: A failed read of a secret at a reload never changes the exit status. \| enforced at crates/mu-cli/src/config_verb.rs `reload` \| boundary test planned in task 2.3
- plan-edges: I8: The wait after a failed read is never more than 1.2 times secret_max. \| enforced at crates/mu-core/src/world/mod.rs `secret_wait` \| boundary test the_largest_secret_waits, up to u32::MAX reads
- plan-edges: I9: A reload that changes names.who or quit_pattern turns the pattern on. \| enforced at crates/mu-core/src/session.rs `apply_open` \| boundary tests a_reload_of_a_pattern_that_is_off_turns_it_on and a_new_quit_pattern_after_one_that_failed
- plan-edges: Probe of the built binary with `mu world show`: `initial = 3600` alone gives `reconnect.initial: is 3600, which is greater than reconnect.max, 60` and exit status 1. `initial = 600` with `max = 600` loads.
- plan-edges: I ran no test. The judgement of the named tests comes from a read of their source.
- plan-fit: pfi-2 is a blocker because the rulebook ranks a third copy so. Its basis is the scenario that needs a service account in `world_reload.rs`. The repeated block is test setup, not code of `mu`.
- plan-fit: The other rows of `## Reuse` name the closest pattern: `fake_op.py`, `an_error_of_op` and `a_new_world_that_cannot_connect_is_told`. The change adds no code of `mu` and no dependency.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 1 | blocker | in-change | false-test | ["artifact",["design.md","D3: The new tests run the built binary with the fake `op`"],"A test that expects the state `reconnecting` sets `reconnect.initial = 3600`."] |  |  |  |  |  | D3 sets reconnect.initial = 3600 and no reconnect.max. The default max is 60, and the configuration check refuses an initial that is greater than max. The reload then refuses the world, so no planned test reaches `added`, exit status 0 or `reconnecting`. The reason in D3 is also wrong: secret_max defaults to 600, so the wait is 10 minutes and not an hour. |
| R-2 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/line-rules/spec.md","Requirement: A bad name is reported once"],"It SHALL record no other bad-name event for that rule until the world connects again."] |  |  |  |  | scope? beyond-scope 0.67; severity? should-fix 0.61 | The changed requirement says that a rule gives no second bad-name event until the world connects again. A reload that changes the line rules also clears the reported errors, so the next bad name gives a second event on the same connection. No scenario holds this input, and Not covered does not list it. |
| R-3 | 1 | 1 | blocker | in-change | drift | ["artifact",["specs/world-sessions/spec.md","Scenario: A new world whose store cannot be reached"],"**GIVEN** a running server with a service account of 1Password, and a fake `op`"] |  |  |  |  | severity? suggestion 0.63 | The new reload tests need a `server.toml` with a 1Password service account. The design shares only `fake_op`, so `world_reload.rs` gets another copy of the `[secrets.onepassword]` block that several test files already write. |
| R-4 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","D3: The new tests run the built binary with the fake `op`"],"The next attempt then starts an hour later, so it cannot change the state before the test reads it."] |  |  |  |  |  | D3 sets only `reconnect.initial = 3600`. The default `reconnect.max` is 60, and the configuration refuses a world whose `initial` is greater than `max`, so the two new reload tests fail with the behavior intact. With a higher `max`, the wait is still not an hour, because the default `secret_max` caps it at 600 seconds. |
| R-5 | 1 | 1 | should-fix | in-change | next-change | ["artifact",["specs/world-connection/spec.md","Requirement: A connect by the server gets attempts after a failed read"],"The server connects a world by itself at its start, after a restore, and at a reload that adds it or turns `autoconnect` on."] |  |  |  |  |  | pap-2: The new requirement lists the connects that the server makes by itself as the start, a restore and a reload. In the code, an add and a rename of a world with `autoconnect` also connect it as the server and get the same attempts, so the list does not match what `mu` does.; ped-6: The new requirement names a connect after a restore, but each scenario starts a server. The existing release tests cover a connect that works and a read that hangs, and none covers a failed read of the secret after a restore. |
| R-6 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/world-connection/spec.md","Scenario: A pattern over the limit of steps"],"**THEN** the game gets both lines, the first one before the journal gets the script error"] |  |  |  |  |  | Task 1.2 proves `A pattern over the limit of steps` with a_quit_pattern_over_the_limit alone. That test counts the script errors and does not check that the game gets the first line before the journal gets the error. The test that decides the order exists, but the task does not name it and its filter does not run it. |
| R-7 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/line-rules/spec.md","Requirement: A bad name is reported once"],"The event SHALL hold at most the first 64 bytes of the name, and `\\u2026` in place of the rest."] |  |  |  |  |  | The limit of 64 bytes has no test at 64 or 65 bytes. The one named test cuts at 63 bytes, because a letter of 2 bytes crosses the limit. It passes with a limit of 63 too. No test shows that a bad name of exactly 64 bytes stays whole with no `…`. |
| R-8 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D3: The new tests run the built binary with the fake `op`"],"Three test files hold the same function `fake_op`, which links the fake into a folder."] |  |  |  |  |  | D3 and task 2.1 collapse three `fake_op` functions, but `world_edit.rs` holds two more inline copies of the same body (symlink of `fake_op.py`, then write `op-state.json`). They stay beside the new shared helper. |
| R-9 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Risks / Trade-offs"],"a merge of the newest `main` shows the conflict"] |  |  |  |  |  | The mitigation of the only risk relies on a comparison with the main spec and a merge of the newest `main`, and no task does either. |
| R-10 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Invariants"],"The error of a failed read of `op` holds the reference one time, whatever the text of `op` repeats."] |  |  |  |  |  | I1 holds `whatever the text of op repeats`, but its unit test and the planned binary test each repeat the reference one time. A replacement of only the first match passes both. |
| R-11 | 1 | 1 | suggestion | in-change |  | ["artifact",["specs/world-sessions/spec.md","Requirement: A reload reports a world whose secret it cannot read"],"IF the world gets more attempts, THEN the line SHALL end with `, and the server tries again`."] |  |  |  |  |  | No scenario reloads a world with `reconnect.mode = "off"` whose store cannot be reached. The line must then not promise another try. Only the missing variable tests a line with no promise, and that is the other cause. |
| R-12 | 1 | 1 | suggestion | in-change |  | ["artifact",["specs/telnet-protocol/spec.md","Requirement: The telnet framer asks the game for a new character set"],"A rejection SHALL keep the set and give one `telnet` message, which says that mu still uses the set unless a newer set waits."] |  |  |  |  | severity? should-fix 0.60 | A game can leave a closed request with no answer and then reject the next one. The framer takes that `REJECTED` as the late answer, gives no message and keeps the next request open, so later sets are not sent. Not covered names only a request that the game never answers, and not this lost rejection of an answered one. |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/spec-connection-secrets/.openspec.yaml | 542f01cdf1e7341eff6edc539d096840afb64e1b |  |
| openspec/changes/spec-connection-secrets/clarify.md | 14d6bd0443d0ea2fc8c09021c689e9f1544990da |  |
| openspec/changes/spec-connection-secrets/design.md | 53f57906ccb59f10c12caa8e0fb9c2731b6961c5 |  |
| openspec/changes/spec-connection-secrets/explore.md | 52392191836d585be34660a3a3a9de6221ef2ced |  |
| openspec/changes/spec-connection-secrets/proposal.md | a0a78f9951076aa7f4583516fec1c39ca23c7b14 |  |
| openspec/changes/spec-connection-secrets/specs/line-rules/spec.md | 0cd3b6ce7255357947e956605151c088c128bc03 |  |
| openspec/changes/spec-connection-secrets/specs/player-names/spec.md | 04c3b5cc1fc9292cef88ae7d7753d06858722f72 |  |
| openspec/changes/spec-connection-secrets/specs/secret-stores/spec.md | 03a511210003d61745842285e5209a9c46d3f2ef |  |
| openspec/changes/spec-connection-secrets/specs/telnet-protocol/spec.md | 2e116c9f175b4b91ac3fcb34c42944e2e10059e6 |  |
| openspec/changes/spec-connection-secrets/specs/world-connection/spec.md | db211f87365f7f6f67ceda45d7e331e85dc743bd |  |
| openspec/changes/spec-connection-secrets/specs/world-sessions/spec.md | 84f15df1d8aa9c9d7d572341f0f9c7d68fb031b2 |  |
| openspec/changes/spec-connection-secrets/tasks.md | sha256:c4bdecbfc73cfcf920e32d0603eb8ea72327bc09142edace49816ebed10c4fbb |  |
