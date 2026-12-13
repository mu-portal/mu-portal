---
verdict: changes-requested
phase: plan
reviewed_at: 2026-12-13T17:52:17+00:00
head: f9d46f60498cf10ad85f99e511cc53b4ff4ad38b
round: 1
next_id: 19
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
| Plan and then implement GitHub issue #415 (a reload applies each setting that an open connection can take at once) | goal | A reload applies the settings of a changed world; The telnet framer takes new settings on an open connection; The telnet framer asks the game for a new character set; A change of the rules ends each capture; A changed idle timer counts from the reload; A reload that turns reconnect off ends the wait |
| A reload applies each changed setting to an open session at once: `keepalive`, `anti_idle`, `line_break`, `match_kib`, `reconnect`, `names`, the line rules, the handlers, `charset`, `columns` and `rows`. | what-changes | A reload applies the settings of a changed world; The telnet framer takes new settings on an open connection |
| `host`, `port`, `tls` and `login` still apply at the next connect, because they belong to the connection. | what-changes | A reload applies the settings of a changed world |
| A changed `charset` switches the decoder and the encoder at once. mu also asks the game for the new set with a CHARSET request, if the telnet options permit it. A changed `columns` or `rows` sends the new window size. | what-changes | The telnet framer takes new settings on an open connection; The telnet framer asks the game for a new character set; A reload applies the settings of a changed world |
| A change of the line rules ends each open capture and turns each slow rule on again. | what-changes | A change of the rules ends each capture |
| A changed `keepalive` or `anti_idle` counts its next time from the reload. | what-changes | A changed idle timer counts from the reload |
| A world that waits to reconnect stops its wait when the reload turns `reconnect` off. | what-changes | A reload that turns reconnect off ends the wait |
| The journal of the world records `settings changed, applied`. | what-changes | A reload records the applied settings |
| **BREAKING**: `mu config reload` and `mu world add` print `<id>: changed, applied`, or name what waits, in place of `<id>: changed, applies at the next connect`. | what-changes | A reload prints each change of a world; An add or a remove of a world that the engine still has |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-1 | plan-fit | blocker | in-change | live_settings.rs cannot import the private fake-game helpers of world_reload.rs, so it makes a third copy of helpers that script_watch.rs already repeats. | design.md > Reuse — "The binary tests: the fake games and the server process of `crates/mu-cli/tests/world_reload.rs`" | In the Reuse row and task 2.1, move game, connected, lines_of, game_gets and reload_lines to crates/mu-cli/tests/support, and use them from all three test files. |  |  | drift |
| R-2 | plan-approach | should-fix | in-change | D1 copies a window and a character set of the session settings, but Settings at head has no such field: the set and the window live only inside the framer factory closure. The retune of D2 cannot read the new values, and the compare of D5 can only compare closures, which differ on every replace. | design.md > D1: The session copies the live fields and keeps the rest pending — "framer factory, window and character set, keepalive, anti-idle, line break" | State in D1 that Settings gains a `tune: Tune` field that `WorldSetup::into_settings` fills from `ResolvedWorld::charset`, `columns` and `rows`, that D2 retunes with it, and that D5 compares it and not the framer factory. |  | severity? blocker 0.79 | unmet-requirement |
| R-3 | plan-edges | should-fix | in-change | The requirement says an unchanged timer keeps its time, and no task tests a reload that leaves the keepalive unchanged; a D4 that resets both timers passes every planned test. | specs/world-sessions/spec.md > Requirement: A changed idle timer counts from the reload — "A timer with no change SHALL keep its time." | In task 2.1, add a paused-clock test to crates/mu-core/tests/portal.rs: keepalive.seconds = 60, 30 s idle, a reload that changes only line_break; assert no IAC NOP at reload + 29 s and one at reload + 30 s. Run it with the task's own command. |  |  | unmet-requirement |
| R-4 | plan-edges | should-fix | in-change | The anti_idle branch of the timer requirement has no scenario and no planned test; only the keepalive case is tested, so a D4 without the last_anti_idle reset passes. | specs/world-sessions/spec.md > Requirement: A changed idle timer counts from the reload — "WHEN a reload changes `keepalive` or `anti_idle` of a connected world, the server SHALL count the next time of that time" | In task 2.1, add a paused-clock test to crates/mu-core/tests/portal.rs: anti_idle in mode idle with 60 s, 30 s idle, a reload that sets 20 s; assert no anti-idle line at reload + 19 s and one at reload + 20 s. |  |  | unmet-requirement |
| R-5 | plan-edges | should-fix | in-change | A login-only reload on an open connection gives new NameSettings whose login differs, so a D5 compare before the D1 patch records a false journal line and publishes Ann; no test checks this. | crates/mu-core/src/player_names.rs:22 — "pub login: Option<PlayerName>," | In the live_settings.rs test of 'A new login waits', also assert that the journal holds no event with the text `settings changed, applied` and that the list_changes count of WatchConfig does not rise after the login-only reload. |  |  | wrong-behaviour |
| R-6 | plan-edges | should-fix | in-change | D6 clears the waiting fields for the state reconnecting, and no scenario or task tests that state or its neighbour connecting; only disconnected and connected are tested. | design.md > D6: The change of a world carries what applied and what waits — "The server clears the waiting fields when the world is `disconnected` or `reconnecting`, and then says that the change a" | In task 3.1, add to crates/mu-cli/tests/world_reload.rs a test with alpha/aria in reconnecting (the game closes, reconnect on with a long wait) whose port changes: assert `alpha/aria: changed, applied`. Add one with the world in connecting (login moment not reached): assert `alpha/aria: changed, port applies at the next connect`. |  |  | wrong-behaviour |
| R-7 | plan-edges | should-fix | in-change | A line break or names change of an open session must count as a change of the list, and no planned test checks the watch for an open session; the existing test changes a disconnected world. | specs/world-sessions/spec.md > Requirement: A reload applies the settings of a changed world — "and a change of them SHALL count as a change of the list of the worlds" | In task 2.1, add to crates/mu-cli/tests/live_settings.rs a test that opens WatchConfig on a connected alpha/aria, changes line_break, reloads, and asserts that list_changes rises while the first connection of the game stays open. |  |  | wrong-behaviour |
| R-8 | plan-edges | should-fix | in-change | Retune with NAWS off is the null case of the window requirement, and no scenario or task tests that it sends nothing and that a later DO NAWS sends the new size. | specs/telnet-protocol/spec.md > Requirement: The telnet framer takes new settings on an open connection — "WHEN it gets a new window size and NAWS is on, it SHALL send the new size." | In task 1.1, add a test to crates/mu-core/tests/telnet_framer.rs: NAWS off, retune to 100 by 40, assert no bytes; then feed DO NAWS and assert the reply holds `IAC SB NAWS 0 100 0 40 IAC SE`. |  |  | wrong-behaviour |
| R-9 | plan-edges | should-fix | in-change | D5 records the journal line in each state, and both journal scenarios use a connected world; no task tests a disconnected world, where D1 takes everything at once. | design.md > D5: The session records `settings changed, applied` — "It records it in each state, as that line does." | In task 2.1, add to crates/mu-cli/tests/live_settings.rs a test with a disconnected alpha/aria whose columns change: assert that the journal holds one event with the text `settings changed, applied`. |  |  | unmet-requirement |
| R-10 | plan-fit | should-fix | in-change | D3 gives Rules the table comparison that is nested inside same_values, and does not say that same_values then calls it. Rules also has a PartialEq that tests something else. | design.md > D3: The session ends the captures when the rules differ — "`Rules` compares the tables of its entries, the same test as `ResolvedWorld::same_values`." | In D3 and Reuse, move the nested tables test to one method of Rules, for example same_tables, and call it from same_values and from the session. Do not use == of Rules. |  |  | drift |
| R-11 | plan-fit | should-fix | in-change | changes_from is planned as a second field-by-field comparison of ResolvedWorld beside same_values, so a field can be compared in one and missed or differ in the other. | design.md > Reuse — "`ResolvedWorld::changes_from`: the field-by-field destructure of `same_values` in `crates/mu-core/src/world/mod.rs`." | In D6, keep one destructure: changes_from compares each field, and same_values becomes the id test plus 'changes_from gives no change'. |  |  | drift |
| R-12 | plan-fit | should-fix | in-change | D5 (session, over Settings) and D6 (server, over ResolvedWorld) each define which fields are live. They already differ on autoconnect: D6 counts it as applied, the journal requirement does not. | design.md > D5: The session records `settings changed, applied` — "The session compares the live fields that it has with the new ones." | Define the live and waiting fields once, in the ResolvedWorld comparison of D6, and let the session use it on the world values that it holds. State there how autoconnect counts. |  |  | drift |
| R-13 | plan-fit | should-fix | in-change | The new Tune struct repeats the charset, columns and rows fields of TelnetSettings, so a setting of the framer must be added to both to apply on a reload. | design.md > D2: A framer takes new settings through `Framer::retune` — "`retune` takes a `Tune` (character set, columns, rows) and gives the bytes to write." | In D2, make TelnetSettings hold a Tune in place of its three fields, so host.rs builds the values once and retune replaces that one field. |  |  | drift |
| R-14 | plan-approach | suggestion | in-change | With no connection the session takes every field, and its name settings carry the login name, so the compare of D5 sees a change of only `login.name` and records `settings changed, applied`, a line the requirement keeps for fields other than login. No scenario and no Not covered item names it. | design.md > D5: The session records `settings changed, applied` — "The session compares the live fields that it has with the new ones. If one differs, it records one echo event of the sys" | Say in D5 that the compare leaves out the login name of the name settings, and add a scenario with only a new `login.name` and no event. |  | severity? should-fix 0.72 |  |
| R-15 | plan-approach | suggestion | in-change | The mitigation of the risk of the branch below names a rebase on each push, and no task holds that step. | design.md > Risks / Trade-offs — "[The branch below edits the same files] → Rebase on each push of that branch." | Add the rebase onto the branch of issue #447 to task 5.1, or drop the mitigation. |  | severity? should-fix 0.80 |  |
| R-16 | plan-edges | suggestion | in-change | The change line names each waiting field, and no scenario fixes the text for three or four fields (the maximum); Not covered does not list it. | specs/config-store/spec.md > Requirement: A reload prints each change of a world — "A change line SHALL name each of `host`, `port`, `tls` and `login` that waits for the next connect." | Add a scenario with all four fields changed on a connected world, with its exact line (for example `alpha/aria: changed, host, port, tls and login apply at the next connect`), and its test in crates/mu-cli/tests/world_reload.rs. |  |  |  |
| R-17 | plan-edges | suggestion | in-change | I4 holds over any sequence of retunes and game answers, an unbounded domain, and its only planned test is one fixed sequence. | design.md > Invariants — "I4: At most one CHARSET request of the framer is open. Enforced: `crates/mu-core/src/framer.rs`. Test: the scenario "A c" | In task 1.1, add a proptest to the proptest! block of crates/mu-core/tests/telnet_framer.rs: a random sequence of retunes and of ACCEPTED, REJECTED and game REQUEST inputs; assert that sent requests minus closing answers never exceeds 1, and that the last request names the latest set. |  |  |  |
| R-18 | plan-edges | suggestion | in-change | No scenario covers a rejection while a newer set waits, and Not covered does not list it; the requirement says the latest set goes out after any answer. | specs/telnet-protocol/spec.md > Requirement: The telnet framer asks the game for a new character set — "It SHALL keep at most one request open, and SHALL send the latest set after the answer." | Add a scenario and a test in crates/mu-core/tests/telnet_framer.rs: an open request for ISO-8859-1, a retune to UTF-8, then REJECTED; assert one telnet message that names ISO-8859-1 and one request for UTF-8. Or list the case under Not covered. |  | severity? should-fix 0.74 |  |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | f9d46f60498cf10ad85f99e511cc53b4ff4ad38b | ed6e258eea5660f7601266e85224c771ee07e0c9c902812837410928c5a1e579 | 7c41ff10a392 | changes-requested | 18 | 0 | 0 | 0 |  |

## Judge

judge: 36 questions, 0.001 USD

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

- plan-approach: The RFC 2066 statements of D2 (a request only after WILL and DO, one open subnegotiation, the client answers a crossing request) were not checked against the RFC text: this agent has no fetch tool.
- plan-approach: D4 holds at head: Keepalive::deadline and the anti-idle deadline both count from the latest of last_write and the last timer, so setting the last timer to now counts from the reload, and down() reads the new reconnect after take_pending.
- plan-approach: D3 holds at head: RuleState::reset exists, and Rules::eq compares whole entries with their layer, so D3 needs the id-and-table compare of same_values that it names.
- plan-edges: I1: A reload closes no open connection \| enforced at crates/mu-core/src/session.rs on_replace (planned) \| boundary test: each live_settings.rs scenario reads its result on the first connection.
- plan-edges: I2: Login, secret, transport and login moment of an open connection stay those of its connect \| enforced at session.rs pending (planned) \| boundary test: 'A connected world with a new port', 'A new login waits'; the NameSettings.login part has none (ped-3).
- plan-edges: I3: A retune keeps the unfinished line \| enforced at crates/mu-core/src/framer.rs (planned) \| boundary test: planned proptest in crates/mu-core/tests/telnet_framer.rs.
- plan-edges: I4: At most one CHARSET request open \| enforced at framer.rs (planned) \| boundary test: one fixed scenario (ped-8).
- plan-edges: I5: A timer with no change keeps its time \| enforced at session.rs D4 (planned) \| boundary test: none (ped-1).
- plan-edges: I6: Retune with the same values sends nothing \| enforced at framer.rs retune (planned) \| boundary test: scenario 'The same values'.
- plan-edges: I7: A reload with the same rules keeps each capture \| enforced at Rules compare, D3 (planned) \| boundary test: scenario 'Another setting during a capture'.
- plan-edges: I8: Waiting fields are cleared only for disconnected and reconnecting \| enforced at the server, D6 (planned) \| boundary test: disconnected only (ped-4).
- plan-edges: I9: A change of the published line break or names counts as a list change \| enforced at session.rs router.changed (planned in D1) \| boundary test: none for an open session (ped-5).
- plan-edges: I10: No journal line for host, port, tls, login, autoconnect or scripts alone \| enforced at session.rs D5 (planned) \| boundary test: 'Only a new port' alone (ped-3).
- plan-edges: I11: A NAWS size byte of 255 is doubled \| enforced at crates/mu-core/src/telnet/parser.rs:252, send_subnegotiation escapes its payload \| existing; holds if retune reuses window_size.
- plan-edges: No enforcement point exists yet as a runnable script; every planned guard is Rust code not yet written, so no probe was run.
- plan-edges: Not raised for the 10-finding limit: a new mu against an older running server gets WorldChange with applied false and waits empty (the proto3 defaults), and no scenario says what line mu prints then. The repository has no version check between client and server.
- plan-fit: pfi-1 takes blocker from the third-copy row of the fit rulebook. No requirement states the test layout: the cited scenario is only one that the planned test file proves.
- plan-fit: The other Reuse rows (Framer::mark, SCRIPTS_APPLIED, the CHARSET codes of telnet.rs) name the closest pattern. No library row applies.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 1 | blocker | in-change | drift | ["artifact",["design.md","Reuse"],"The binary tests: the fake games and the server process of `crates/mu-cli/tests/world_reload.rs`"] |  |  |  |  |  | live_settings.rs cannot import the private fake-game helpers of world_reload.rs, so it makes a third copy of helpers that script_watch.rs already repeats. |
| R-2 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D1: The session copies the live fields and keeps the rest pending"],"framer factory, window and character set, keepalive, anti-idle, line break"] |  |  |  |  | severity? blocker 0.79 | D1 copies a window and a character set of the session settings, but Settings at head has no such field: the set and the window live only inside the framer factory closure. The retune of D2 cannot read the new values, and the compare of D5 can only compare closures, which differ on every replace. |
| R-3 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/world-sessions/spec.md","Requirement: A changed idle timer counts from the reload"],"A timer with no change SHALL keep its time."] |  |  |  |  |  | The requirement says an unchanged timer keeps its time, and no task tests a reload that leaves the keepalive unchanged; a D4 that resets both timers passes every planned test. |
| R-4 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/world-sessions/spec.md","Requirement: A changed idle timer counts from the reload"],"WHEN a reload changes `keepalive` or `anti_idle` of a connected world, the server SHALL count the next time of that timer from the reload."] |  |  |  |  |  | The anti_idle branch of the timer requirement has no scenario and no planned test; only the keepalive case is tested, so a D4 without the last_anti_idle reset passes. |
| R-5 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["path","crates/mu-core/src/player_names.rs",22] |  |  |  |  |  | A login-only reload on an open connection gives new NameSettings whose login differs, so a D5 compare before the D1 patch records a false journal line and publishes Ann; no test checks this. |
| R-6 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D6: The change of a world carries what applied and what waits"],"The server clears the waiting fields when the world is `disconnected` or `reconnecting`, and then says that the change applied."] |  |  |  |  |  | D6 clears the waiting fields for the state reconnecting, and no scenario or task tests that state or its neighbour connecting; only disconnected and connected are tested. |
| R-7 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/world-sessions/spec.md","Requirement: A reload applies the settings of a changed world"],"and a change of them SHALL count as a change of the list of the worlds"] |  |  |  |  |  | A line break or names change of an open session must count as a change of the list, and no planned test checks the watch for an open session; the existing test changes a disconnected world. |
| R-8 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/telnet-protocol/spec.md","Requirement: The telnet framer takes new settings on an open connection"],"WHEN it gets a new window size and NAWS is on, it SHALL send the new size."] |  |  |  |  |  | Retune with NAWS off is the null case of the window requirement, and no scenario or task tests that it sends nothing and that a later DO NAWS sends the new size. |
| R-9 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D5: The session records `settings changed, applied`"],"It records it in each state, as that line does."] |  |  |  |  |  | D5 records the journal line in each state, and both journal scenarios use a connected world; no task tests a disconnected world, where D1 takes everything at once. |
| R-10 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D3: The session ends the captures when the rules differ"],"`Rules` compares the tables of its entries, the same test as `ResolvedWorld::same_values`."] |  |  |  |  |  | D3 gives Rules the table comparison that is nested inside same_values, and does not say that same_values then calls it. Rules also has a PartialEq that tests something else. |
| R-11 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","Reuse"],"`ResolvedWorld::changes_from`: the field-by-field destructure of `same_values` in `crates/mu-core/src/world/mod.rs`."] |  |  |  |  |  | changes_from is planned as a second field-by-field comparison of ResolvedWorld beside same_values, so a field can be compared in one and missed or differ in the other. |
| R-12 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D5: The session records `settings changed, applied`"],"The session compares the live fields that it has with the new ones."] |  |  |  |  |  | D5 (session, over Settings) and D6 (server, over ResolvedWorld) each define which fields are live. They already differ on autoconnect: D6 counts it as applied, the journal requirement does not. |
| R-13 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D2: A framer takes new settings through `Framer::retune`"],"`retune` takes a `Tune` (character set, columns, rows) and gives the bytes to write."] |  |  |  |  |  | The new Tune struct repeats the charset, columns and rows fields of TelnetSettings, so a setting of the framer must be added to both to apply on a reload. |
| R-14 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D5: The session records `settings changed, applied`"],"The session compares the live fields that it has with the new ones. If one differs, it records one echo event of the system"] |  |  |  |  | severity? should-fix 0.72 | With no connection the session takes every field, and its name settings carry the login name, so the compare of D5 sees a change of only `login.name` and records `settings changed, applied`, a line the requirement keeps for fields other than login. No scenario and no Not covered item names it. |
| R-15 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Risks / Trade-offs"],"[The branch below edits the same files] \\u2192 Rebase on each push of that branch."] |  |  |  |  | severity? should-fix 0.80 | The mitigation of the risk of the branch below names a rebase on each push, and no task holds that step. |
| R-16 | 1 | 1 | suggestion | in-change |  | ["artifact",["specs/config-store/spec.md","Requirement: A reload prints each change of a world"],"A change line SHALL name each of `host`, `port`, `tls` and `login` that waits for the next connect."] |  |  |  |  |  | The change line names each waiting field, and no scenario fixes the text for three or four fields (the maximum); Not covered does not list it. |
| R-17 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Invariants"],"I4: At most one CHARSET request of the framer is open. Enforced: `crates/mu-core/src/framer.rs`. Test: the scenario \\"A change while a request is open\\"."] |  |  |  |  |  | I4 holds over any sequence of retunes and game answers, an unbounded domain, and its only planned test is one fixed sequence. |
| R-18 | 1 | 1 | suggestion | in-change |  | ["artifact",["specs/telnet-protocol/spec.md","Requirement: The telnet framer asks the game for a new character set"],"It SHALL keep at most one request open, and SHALL send the latest set after the answer."] |  |  |  |  | severity? should-fix 0.74 | No scenario covers a rejection while a newer set waits, and Not covered does not list it; the requirement says the latest set goes out after any answer. |
