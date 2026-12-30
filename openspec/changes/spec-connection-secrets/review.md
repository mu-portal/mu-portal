---
verdict: approve
phase: plan
reviewed_at: 2026-12-30T13:53:02+00:00
head: d510bff9d52ad1b4ef526a2a85a0ce430ee167d8
round: 2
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

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | e1ecc6b4a8a39ea75e99242cc2febaa581b7b7fa | 1198dfa5ac41829966ef6fd5d467e701dd0736608170901ee2238f637bbcf8cf | deea8c8115f8 | changes-requested | 12 | 0 | 0 | 0 |  |
| 2 | plan | check | d510bff9d52ad1b4ef526a2a85a0ce430ee167d8 | 516fad0e888f2444866951569da0adb2fd8cc05adb716c1ccf7dc353b5408f7b | 3f3c4129dd33 | approve | 0 | 0 | 0 | 0 |  |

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
| R-1 | 1 | 1 | blocker | in-change | false-test | ["artifact",["design.md","D3: The new tests run the built binary with the fake `op`"],"A test that expects the state `reconnecting` sets `reconnect.initial = 3600`."] | fixed | d510bff9d52ad1b4ef526a2a85a0ce430ee167d8 | 1 |  |  | D3 sets reconnect.initial = 3600 and no reconnect.max. The default max is 60, and the configuration check refuses an initial that is greater than max. The reload then refuses the world, so no planned test reaches `added`, exit status 0 or `reconnecting`. The reason in D3 is also wrong: secret_max defaults to 600, so the wait is 10 minutes and not an hour. |
| R-2 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/line-rules/spec.md","Requirement: A bad name is reported once"],"It SHALL record no other bad-name event for that rule until the world connects again."] | fixed | d510bff9d52ad1b4ef526a2a85a0ce430ee167d8 | 1 |  | scope? beyond-scope 0.67; severity? should-fix 0.61 | The changed requirement says that a rule gives no second bad-name event until the world connects again. A reload that changes the line rules also clears the reported errors, so the next bad name gives a second event on the same connection. No scenario holds this input, and Not covered does not list it. |
| R-3 | 1 | 1 | blocker | in-change | drift | ["artifact",["specs/world-sessions/spec.md","Scenario: A new world whose store cannot be reached"],"**GIVEN** a running server with a service account of 1Password, and a fake `op`"] | fixed | d510bff9d52ad1b4ef526a2a85a0ce430ee167d8 | 1 |  | severity? suggestion 0.63 | The new reload tests need a `server.toml` with a 1Password service account. The design shares only `fake_op`, so `world_reload.rs` gets another copy of the `[secrets.onepassword]` block that several test files already write. |
| R-4 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","D3: The new tests run the built binary with the fake `op`"],"The next attempt then starts an hour later, so it cannot change the state before the test reads it."] | fixed | d510bff9d52ad1b4ef526a2a85a0ce430ee167d8 | 1 |  |  | D3 sets only `reconnect.initial = 3600`. The default `reconnect.max` is 60, and the configuration refuses a world whose `initial` is greater than `max`, so the two new reload tests fail with the behavior intact. With a higher `max`, the wait is still not an hour, because the default `secret_max` caps it at 600 seconds. |
| R-5 | 1 | 1 | should-fix | in-change | next-change | ["artifact",["specs/world-connection/spec.md","Requirement: A connect by the server gets attempts after a failed read"],"The server connects a world by itself at its start, after a restore, and at a reload that adds it or turns `autoconnect` on."] | fixed | d510bff9d52ad1b4ef526a2a85a0ce430ee167d8 | 1 |  |  | pap-2: The new requirement lists the connects that the server makes by itself as the start, a restore and a reload. In the code, an add and a rename of a world with `autoconnect` also connect it as the server and get the same attempts, so the list does not match what `mu` does.; ped-6: The new requirement names a connect after a restore, but each scenario starts a server. The existing release tests cover a connect that works and a read that hangs, and none covers a failed read of the secret after a restore. |
| R-6 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/world-connection/spec.md","Scenario: A pattern over the limit of steps"],"**THEN** the game gets both lines, the first one before the journal gets the script error"] | fixed | d510bff9d52ad1b4ef526a2a85a0ce430ee167d8 | 1 |  |  | Task 1.2 proves `A pattern over the limit of steps` with a_quit_pattern_over_the_limit alone. That test counts the script errors and does not check that the game gets the first line before the journal gets the error. The test that decides the order exists, but the task does not name it and its filter does not run it. |
| R-7 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/line-rules/spec.md","Requirement: A bad name is reported once"],"The event SHALL hold at most the first 64 bytes of the name, and `\\u2026` in place of the rest."] | fixed | d510bff9d52ad1b4ef526a2a85a0ce430ee167d8 | 1 |  |  | The limit of 64 bytes has no test at 64 or 65 bytes. The one named test cuts at 63 bytes, because a letter of 2 bytes crosses the limit. It passes with a limit of 63 too. No test shows that a bad name of exactly 64 bytes stays whole with no `…`. |
| R-8 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D3: The new tests run the built binary with the fake `op`"],"Three test files hold the same function `fake_op`, which links the fake into a folder."] | fixed | d510bff9d52ad1b4ef526a2a85a0ce430ee167d8 | 1 |  |  | D3 and task 2.1 collapse three `fake_op` functions, but `world_edit.rs` holds two more inline copies of the same body (symlink of `fake_op.py`, then write `op-state.json`). They stay beside the new shared helper. |
| R-9 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Risks / Trade-offs"],"a merge of the newest `main` shows the conflict"] | fixed | d510bff9d52ad1b4ef526a2a85a0ce430ee167d8 | 1 |  |  | The mitigation of the only risk relies on a comparison with the main spec and a merge of the newest `main`, and no task does either. |
| R-10 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Invariants"],"The error of a failed read of `op` holds the reference one time, whatever the text of `op` repeats."] | fixed | d510bff9d52ad1b4ef526a2a85a0ce430ee167d8 | 1 |  |  | I1 holds `whatever the text of op repeats`, but its unit test and the planned binary test each repeat the reference one time. A replacement of only the first match passes both. |
| R-11 | 1 | 1 | suggestion | in-change |  | ["artifact",["specs/world-sessions/spec.md","Requirement: A reload reports a world whose secret it cannot read"],"IF the world gets more attempts, THEN the line SHALL end with `, and the server tries again`."] | fixed | d510bff9d52ad1b4ef526a2a85a0ce430ee167d8 | 1 |  |  | No scenario reloads a world with `reconnect.mode = "off"` whose store cannot be reached. The line must then not promise another try. Only the missing variable tests a line with no promise, and that is the other cause. |
| R-12 | 1 | 1 | suggestion | in-change |  | ["artifact",["specs/telnet-protocol/spec.md","Requirement: The telnet framer asks the game for a new character set"],"A rejection SHALL keep the set and give one `telnet` message, which says that mu still uses the set unless a newer set waits."] | fixed | d510bff9d52ad1b4ef526a2a85a0ce430ee167d8 | 1 |  | severity? should-fix 0.60 | A game can leave a closed request with no answer and then reject the next one. The framer takes that `REJECTED` as the late answer, gives no message and keeps the next request open, so later sets are not sent. Not covered names only a request that the game never answers, and not this lost rejection of an answered one. |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/spec-connection-secrets/.openspec.yaml | 542f01cdf1e7341eff6edc539d096840afb64e1b |  |
| openspec/changes/spec-connection-secrets/clarify.md | 14d6bd0443d0ea2fc8c09021c689e9f1544990da |  |
| openspec/changes/spec-connection-secrets/design.md | 67012e4d9e4a8ae11c62e0597df4e94de0e36d14 |  |
| openspec/changes/spec-connection-secrets/explore.md | 52392191836d585be34660a3a3a9de6221ef2ced |  |
| openspec/changes/spec-connection-secrets/proposal.md | d7fe3ce98cc339ff0e58290e480339de92021993 |  |
| openspec/changes/spec-connection-secrets/specs/line-rules/spec.md | bdc6f4c278781013c989506078b98385ee980b2f |  |
| openspec/changes/spec-connection-secrets/specs/player-names/spec.md | 04c3b5cc1fc9292cef88ae7d7753d06858722f72 |  |
| openspec/changes/spec-connection-secrets/specs/secret-stores/spec.md | 03a511210003d61745842285e5209a9c46d3f2ef |  |
| openspec/changes/spec-connection-secrets/specs/telnet-protocol/spec.md | 2e116c9f175b4b91ac3fcb34c42944e2e10059e6 |  |
| openspec/changes/spec-connection-secrets/specs/world-connection/spec.md | fa2516539a590e2c3245d16a29f95aa96e536555 |  |
| openspec/changes/spec-connection-secrets/specs/world-sessions/spec.md | 84f15df1d8aa9c9d7d572341f0f9c7d68fb031b2 |  |
| openspec/changes/spec-connection-secrets/tasks.md | sha256:daac34258dc75103110f6681a27f3d1c74c339a3771a2dcca4f32d0e991b7fee |  |
