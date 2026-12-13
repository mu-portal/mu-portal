---
verdict: approve
phase: plan
reviewed_at: 2026-12-13T18:35:01+00:00
head: 089d6c01d201bffc7b789f80964ea5025a2892c6
round: 2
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

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | f9d46f60498cf10ad85f99e511cc53b4ff4ad38b | ed6e258eea5660f7601266e85224c771ee07e0c9c902812837410928c5a1e579 | 7c41ff10a392 | changes-requested | 18 | 0 | 0 | 0 |  |
| 2 | plan | check | 089d6c01d201bffc7b789f80964ea5025a2892c6 | 07d62c6bbad35d77fa5b34d860f0ac7b2b03c91b5f781e565827092ac8a10f5f | a41bb3cdea5f | approve | 0 | 0 | 0 | 0 |  |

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
| R-1 | 1 | 1 | blocker | in-change | drift | ["artifact",["design.md","Reuse"],"The binary tests: the fake games and the server process of `crates/mu-cli/tests/world_reload.rs`"] | fixed | 089d6c01d201bffc7b789f80964ea5025a2892c6 | 1 |  |  | live_settings.rs cannot import the private fake-game helpers of world_reload.rs, so it makes a third copy of helpers that script_watch.rs already repeats. |
| R-2 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D1: The session copies the live fields and keeps the rest pending"],"framer factory, window and character set, keepalive, anti-idle, line break"] | fixed | 089d6c01d201bffc7b789f80964ea5025a2892c6 | 1 |  | severity? blocker 0.79 | D1 copies a window and a character set of the session settings, but Settings at head has no such field: the set and the window live only inside the framer factory closure. The retune of D2 cannot read the new values, and the compare of D5 can only compare closures, which differ on every replace. |
| R-3 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/world-sessions/spec.md","Requirement: A changed idle timer counts from the reload"],"A timer with no change SHALL keep its time."] | fixed | 089d6c01d201bffc7b789f80964ea5025a2892c6 | 1 |  |  | The requirement says an unchanged timer keeps its time, and no task tests a reload that leaves the keepalive unchanged; a D4 that resets both timers passes every planned test. |
| R-4 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/world-sessions/spec.md","Requirement: A changed idle timer counts from the reload"],"WHEN a reload changes `keepalive` or `anti_idle` of a connected world, the server SHALL count the next time of that timer from the reload."] | fixed | 089d6c01d201bffc7b789f80964ea5025a2892c6 | 1 |  |  | The anti_idle branch of the timer requirement has no scenario and no planned test; only the keepalive case is tested, so a D4 without the last_anti_idle reset passes. |
| R-5 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["path","crates/mu-core/src/player_names.rs",22] | fixed | 089d6c01d201bffc7b789f80964ea5025a2892c6 | 1 |  |  | A login-only reload on an open connection gives new NameSettings whose login differs, so a D5 compare before the D1 patch records a false journal line and publishes Ann; no test checks this. |
| R-6 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D6: The change of a world carries what applied and what waits"],"The server clears the waiting fields when the world is `disconnected` or `reconnecting`, and then says that the change applied."] | fixed | 089d6c01d201bffc7b789f80964ea5025a2892c6 | 1 |  |  | D6 clears the waiting fields for the state reconnecting, and no scenario or task tests that state or its neighbour connecting; only disconnected and connected are tested. |
| R-7 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/world-sessions/spec.md","Requirement: A reload applies the settings of a changed world"],"and a change of them SHALL count as a change of the list of the worlds"] | fixed | 089d6c01d201bffc7b789f80964ea5025a2892c6 | 1 |  |  | A line break or names change of an open session must count as a change of the list, and no planned test checks the watch for an open session; the existing test changes a disconnected world. |
| R-8 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/telnet-protocol/spec.md","Requirement: The telnet framer takes new settings on an open connection"],"WHEN it gets a new window size and NAWS is on, it SHALL send the new size."] | fixed | 089d6c01d201bffc7b789f80964ea5025a2892c6 | 1 |  |  | Retune with NAWS off is the null case of the window requirement, and no scenario or task tests that it sends nothing and that a later DO NAWS sends the new size. |
| R-9 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D5: The session records `settings changed, applied`"],"It records it in each state, as that line does."] | fixed | 089d6c01d201bffc7b789f80964ea5025a2892c6 | 1 |  |  | D5 records the journal line in each state, and both journal scenarios use a connected world; no task tests a disconnected world, where D1 takes everything at once. |
| R-10 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D3: The session ends the captures when the rules differ"],"`Rules` compares the tables of its entries, the same test as `ResolvedWorld::same_values`."] | fixed | 089d6c01d201bffc7b789f80964ea5025a2892c6 | 1 |  |  | D3 gives Rules the table comparison that is nested inside same_values, and does not say that same_values then calls it. Rules also has a PartialEq that tests something else. |
| R-11 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","Reuse"],"`ResolvedWorld::changes_from`: the field-by-field destructure of `same_values` in `crates/mu-core/src/world/mod.rs`."] | fixed | 089d6c01d201bffc7b789f80964ea5025a2892c6 | 1 |  |  | changes_from is planned as a second field-by-field comparison of ResolvedWorld beside same_values, so a field can be compared in one and missed or differ in the other. |
| R-12 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D5: The session records `settings changed, applied`"],"The session compares the live fields that it has with the new ones."] | fixed | 089d6c01d201bffc7b789f80964ea5025a2892c6 | 1 |  |  | D5 (session, over Settings) and D6 (server, over ResolvedWorld) each define which fields are live. They already differ on autoconnect: D6 counts it as applied, the journal requirement does not. |
| R-13 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D2: A framer takes new settings through `Framer::retune`"],"`retune` takes a `Tune` (character set, columns, rows) and gives the bytes to write."] | fixed | 089d6c01d201bffc7b789f80964ea5025a2892c6 | 1 |  |  | The new Tune struct repeats the charset, columns and rows fields of TelnetSettings, so a setting of the framer must be added to both to apply on a reload. |
| R-14 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D5: The session records `settings changed, applied`"],"The session compares the live fields that it has with the new ones. If one differs, it records one echo event of the system"] | fixed | 089d6c01d201bffc7b789f80964ea5025a2892c6 | 1 |  | severity? should-fix 0.72 | With no connection the session takes every field, and its name settings carry the login name, so the compare of D5 sees a change of only `login.name` and records `settings changed, applied`, a line the requirement keeps for fields other than login. No scenario and no Not covered item names it. |
| R-15 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Risks / Trade-offs"],"[The branch below edits the same files] \\u2192 Rebase on each push of that branch."] | fixed | 089d6c01d201bffc7b789f80964ea5025a2892c6 | 1 |  | severity? should-fix 0.80 | The mitigation of the risk of the branch below names a rebase on each push, and no task holds that step. |
| R-16 | 1 | 1 | suggestion | in-change |  | ["artifact",["specs/config-store/spec.md","Requirement: A reload prints each change of a world"],"A change line SHALL name each of `host`, `port`, `tls` and `login` that waits for the next connect."] | fixed | 089d6c01d201bffc7b789f80964ea5025a2892c6 | 1 |  |  | The change line names each waiting field, and no scenario fixes the text for three or four fields (the maximum); Not covered does not list it. |
| R-17 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Invariants"],"I4: At most one CHARSET request of the framer is open. Enforced: `crates/mu-core/src/framer.rs`. Test: the scenario \\"A change while a request is open\\"."] | fixed | 089d6c01d201bffc7b789f80964ea5025a2892c6 | 1 |  |  | I4 holds over any sequence of retunes and game answers, an unbounded domain, and its only planned test is one fixed sequence. |
| R-18 | 1 | 1 | suggestion | in-change |  | ["artifact",["specs/telnet-protocol/spec.md","Requirement: The telnet framer asks the game for a new character set"],"It SHALL keep at most one request open, and SHALL send the latest set after the answer."] | fixed | 089d6c01d201bffc7b789f80964ea5025a2892c6 | 1 |  | severity? should-fix 0.74 | No scenario covers a rejection while a newer set waits, and Not covered does not list it; the requirement says the latest set goes out after any answer. |
