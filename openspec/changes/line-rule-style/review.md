---
verdict: approve
phase: plan
reviewed_at: 2026-12-29T22:22:26+00:00
head: 1006fac64cfe8dc1b2ea679b700b06f8fc431502
round: 2
next_id: 14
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
| Issue #930: a line rule gives a style to a line or to the text that it matches. | goal | A rule is a match part and actions; The action style is a table of fields; The field on chooses the text of a style; A line has a kind and no part of the theme |
| The name of my character in a color, in each pose of a scene. | goal | The field on chooses the text of a style; Only a line of the game gets the style of a rule; Each part of the chrome has a style |
| A line rule gets the action `style`, in each layer that can hold a rule: the character, the game, a type and `global.toml`. | what-changes | A rule is a match part and actions; The action style is a table of fields; A rule with style takes no until; The styles of the rules follow the order of the check |
| The style applies to each match of the pattern, to the whole line, or to one named group of the pattern. | what-changes | The field on chooses the text of a style |
| A style can replace, add or remove a part of the style of the game, or reset it. | what-changes | The action style is a table of fields; A style of a rule changes only the fields that it names; The earlier rule wins each field |
| The client finds the text when it shows a line in an output pane. So the style also shows on lines from before the rule, and a reload changes the lines on the screen at once. | what-changes | ListWorlds gives the style rules of a world; A change of the style rules counts in the watch; A line has a kind and no part of the theme; Only a line of the game gets the style of a rule; A change of the style rules changes the lines that a pane holds; A pattern that fails turns its style off in the client; A panic in a match does not end the client; Each part of the chrome has a style |
| `mu world match --styles` prints the styles that the rules give to each line. | what-changes | `mu world match --styles` shows the styles of each line; The form of a printed style |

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
| 1 | plan | pass | 5ded1f77f08297c95e91bbbdd197dcd5d57b99cb | 088136ba360c3c4915286e65048f28623c60c97ef850a2cc3f5a71ca9fbf1f46 | 89dbfb494b46 | approve-with-notes | 13 | 0 | 0 | 0 |  |
| 2 | plan | check | 1006fac64cfe8dc1b2ea679b700b06f8fc431502 | 919bb517b182b8d19b5670bc052678e98baa967fa5c8a5291981a21dc25b9dd9 | 6d48d2ae4d31 | approve | 0 | 0 | 0 | 0 |  |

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
| R-1 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/client-model/spec.md","Scenario: A connect turns the rule on again"],"the core runs `slow` on that line, and the text `aab` is bold"] | fixed | 1006fac64cfe8dc1b2ea679b700b06f8fc431502 | 1 |  |  | pap-1: In the terminal client a connect does not keep a failed rule on: D8 makes the window read its old lines again, and the line that failed turns the rule off again, with a new warning, before a new line comes.; ped-3: A connect does not turn a failed rule on for the pane that still holds the failing line. The connect raises the number of the pane, the client reads its page again, the old line fails again, and the rule is off with a second warning before the next line comes. The planned test can pass because it need not read a page between the connect and the line. |
| R-2 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D6: Joined styles become plain runs"],"so the color of a rule wins over the color of a link"] | fixed | 1006fac64cfe8dc1b2ea679b700b06f8fc431502 | 1 |  |  | D6 says that the color of a rule wins over the color of a link, but the TUI drops a default color and an attribute that is off, so a rule with `fg = "default"` or `underline = false` leaves a link in the link style. |
| R-3 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","Goals / Non-Goals"],"A bad pattern costs a client one short pause and no more."] | fixed | 1006fac64cfe8dc1b2ea679b700b06f8fc431502 | 1 |  |  | The goal that a bad pattern costs one short pause has no enforcement point for a page. The guard judges one rule on one line, so a pattern that stays just under the backtrack limit on each line never goes off and holds the core lock for the sum of a page of 200 to 1000 lines. |
| R-4 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/client-model/spec.md","Requirement: A pattern that fails turns its style off in the client"],"A result of a slow match SHALL stand for its line."] | fixed | 1006fac64cfe8dc1b2ea679b700b06f8fc431502 | 1 |  |  | The spec says that the result of a slow match stands for its line, and the pane cannot keep it. The rule goes off on that line, the number of the pane rises, and the client reads the line again with the rule off, so the style goes. Only a unit test of the finder covers the sentence. |
| R-5 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D4: `World` carries the style rules"],"A client that cannot read a rule, because the pattern does not compile or a field is unknown, counts it as a rule that failed (D7)."] | fixed | 1006fac64cfe8dc1b2ea679b700b06f8fc431502 | 1 |  |  | D4 states that a rule which the client cannot read counts as a failed rule, and no task creates or tests that path. Without it, one unknown field or one pattern of a newer server can drop the whole list or go off with no warning. |
| R-6 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/config-store/spec.md","Requirement: A change of the style rules counts in the watch"],"WHEN a reload changes the style rules or the `match_kib` of a listed world"] | fixed | 1006fac64cfe8dc1b2ea679b700b06f8fc431502 | 1 |  |  | The requirement makes a change of `match_kib` alone count in the watch, and no scenario and no test changes only that value, neither at the server nor in the core that compares the rules. |
| R-7 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D7: A failed rule goes off, for one world, with one warning"],"The call wakes the driver only if an error came."] | fixed | 1006fac64cfe8dc1b2ea679b700b06f8fc431502 | 1 |  |  | No named test covers a pattern that fails first in a page read, which is the usual path: a reload adds a bad pattern while old lines are on the screen. D7 gives that path its own notice and wake, and the scenario of the warning sends new lines only. |
| R-8 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["tasks.md","4. The way to a client"],"cargo nextest run -p mu-cli --test live_settings --locked -E 'test(/count/)'"] | fixed | 1006fac64cfe8dc1b2ea679b700b06f8fc431502 | 1 |  |  | The verification of task 4.2 does not run one of its three tests. The filter takes names with `count`, and `a_new_style_of_a_world_with_no_session` does not hold that text, so the task passes with the case of a world with no session broken or missing. |
| R-9 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D3: A module `line_style` of `mu-config` holds the rules, the checks and the finder"],"An engine error turns the rule off too, as the name finder does"] | fixed | 1006fac64cfe8dc1b2ea679b700b06f8fc431502 | 1 |  |  | D2 does not move the off-policy of guarded_captures in mu-core (engine error turns off, panic text replaced), so StyleFinder in mu-config must write it a second time. |
| R-10 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D4: `World` carries the style rules"],"a map from a field to its value as TOML text, the form of the theme in `GetClientConfigResponse`"] | fixed | 1006fac64cfe8dc1b2ea679b700b06f8fc431502 | 1 |  | severity? suggestion 0.85 | D4 sends a style as field-to-TOML-text like the theme reply, but names no shared encode or decode; theme.rs does both inline in Theme::to_reply and from_reply. |
| R-11 | 1 | 1 | suggestion | in-change |  | ["artifact",["specs/client-model/spec.md","Requirement: A style of a rule changes only the fields that it names"],"`false` SHALL turn an attribute off, and `default` SHALL give the color of the terminal"] | fixed | 1006fac64cfe8dc1b2ea679b700b06f8fc431502 | 1 |  | severity? should-fix 0.71 | On a URL, a rule with `fg = "default"` or `underline = false` has no effect on the screen. The core gives plain runs, and the terminal client then reads the default color as no color and lays the theme part `link` under it. |
| R-12 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D4: `World` carries the style rules"],"The style has `reset`, `on` and a map from a field to its value as TOML text"] | fixed | 1006fac64cfe8dc1b2ea679b700b06f8fc431502 | 1 |  |  | A style goes to a map of TOML texts at the server and back through the parser in the client, and only fixed examples test that trip. The domain holds each color form, three states of each attribute, `reset` and any group name in `on`. |
| R-13 | 1 | 1 | suggestion | in-change |  | ["artifact",["specs/line-rules/spec.md","Requirement: The field on chooses the text of a style"],"A match or a group with no text SHALL get no style."] | fixed | 1006fac64cfe8dc1b2ea679b700b06f8fc431502 | 1 |  | severity? should-fix 0.64 | Two edges of `on = "line"` have no stated result: a pattern that matches with no text, such as `^`, on a line with text, and `^$` on an empty line. One sentence gives the whole line a style if the pattern matches, and another gives a match with no text none. |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/line-rule-style/.openspec.yaml | 32133ccb661bb669edcffc82c192b655cbb592bf |  |
| openspec/changes/line-rule-style/clarify.md | c3828e2cc57e7e029acc58512bbbd7dafec03399 |  |
| openspec/changes/line-rule-style/design.md | 28b4810bec779a26e8f459d13beece5354e8a049 |  |
| openspec/changes/line-rule-style/explore.md | 893c3dc5c307f99cd9005befd6d806b6485b4c42 |  |
| openspec/changes/line-rule-style/proposal.md | 156bd741acb7416c8d83143eedd7f298a2350390 |  |
| openspec/changes/line-rule-style/specs/client-model/spec.md | a6b47f3fa1734d0c2baa9756a6cc3e43972301c3 |  |
| openspec/changes/line-rule-style/specs/client-theme/spec.md | d8158970e755648c0e43818cf5af64f3c44d5c65 |  |
| openspec/changes/line-rule-style/specs/config-store/spec.md | 53a7f6e8159ed0c509256ad77aab14dd6528506b |  |
| openspec/changes/line-rule-style/specs/line-rules/spec.md | 12f7551c2a28743bedc7d5b5c681eb1cb011e64a |  |
| openspec/changes/line-rule-style/tasks.md | sha256:7a13cf23771b8447915567966646632ff2329ad07cb6e4f9544a00abfc31f5f0 |  |
