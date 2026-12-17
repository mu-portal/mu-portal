---
verdict: approve
phase: plan
reviewed_at: 2026-12-17T18:01:33+00:00
head: 67ad0f548f3d0541f97a5ade1aea1b6f788e5572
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
| Refuse a layout save that started from an older version. | goal | A save names the version that it started from; A change of an older layout is not saved |
| The server gives each layout a version, and each reply that holds a layout holds its version. | goal | Each layout has a version |
| A write of a layout names the version that it started from. If the file holds another version, the server refuses the write, and the client says so and shows the layout of the server. | goal | A save names the version that it started from; SaveLayout writes a layout file; A change of an older layout is not saved; A failed save puts the layout of the server back |
| The server reads the file under its write lock before it compares, so it also finds a hand edit. | goal | A save names the version that it started from; An edit starts from the file |
| Two quick changes of one client both land. So the saves of a client go one after the other, and the reply to a save gives the new version. | goal | The saves of one client go in their order; A save names the version that it started from; No configuration applies while a save runs |
| Each layout file has a version, which comes from its content. Each reply of the API that holds a layout holds its version: `GetClientConfig`, `ListLayouts` and `EditLayout`. The reply of `SaveLayout` holds the version of the file that it wrote. | what-changes | Each layout has a version; A save names the version that it started from |
| **BREAKING** for a caller of the API: `SaveLayout` names the version that it started from, or no version for a new layout. If the file holds another version, the server refuses the save and writes nothing. So a save with no version no longer replaces a layout. | what-changes | A save names the version that it started from; SaveLayout writes a layout file |
| `EditLayout` starts from the file and not from the last loaded configuration. So it keeps a hand edit that the server did not reload. | what-changes | An edit starts from the file |
| `EditLayout` of a built-in layout no longer replaces a layout that has the new name, unless the request says so. The commands of `mu layout` that change a layout get the flag `--replace`. | what-changes | An edit replaces another layout only on request; EditLayout refuses what it cannot save |
| A client sends its saves and its choices of a layout one after the other. Each save names the version that the save before it gave. While one runs or waits, the client applies no configuration, so its own older save does not take back a newer change. | what-changes | The saves of one client go in their order; No configuration applies while a save runs |
| The client asks for a confirmation before a save replaces a layout that it did not start from. You confirm with the same change again. | what-changes | A new layout with a taken name waits for a confirmation; The same save again replaces the layout |
| If another device or an editor changed the layout first, your change is not saved. The warning is `the layout mine changed on the server first, so this change is not saved`, and the screen shows the layout of the server. You make the change again. | what-changes | A change of an older layout is not saved; A failed save puts the layout of the server back |
| A change of the layout `default` on the device `laptop` makes the layout `laptop`, as today. If a layout `laptop` exists, nothing is saved now. The warning is `a layout named laptop exists. Do the same again to replace it, or use /layout save <name>`. Today the old layout is lost with no word, also with only one client. | what-changes | A new layout with a taken name waits for a confirmation; Each finished change saves the layout |
| `/layout save evening` does the same if another layout named `evening` exists. If `evening` is the layout on the screen, the command saves it with no question. | what-changes | A new layout with a taken name waits for a confirmation; The layout commands choose and name a layout |
| "The same" means the same name and the same content, so a drag has to end at the same size. Another change or choice of a layout in between, or a new version of the layout that exists, asks again. No time limit ends it. | what-changes | The same save again replaces the layout |
| `mu layout hide default tabs` with a layout `laptop` ends with exit status 1 and names the flag `--replace`. | what-changes | An edit replaces another layout only on request |
| If a save is refused, each change that you made after it and that still waits is dropped too. One warning comes, and the screen shows the layout of the server. A choice that waits, such as `/layout use`, still goes. | what-changes | The saves of one client go in their order; A failed save puts the layout of the server back |
| If the server refuses `/layout use`, the warning comes as today, but the layout on the screen and an arrange mode stay as they are. The command changed nothing on the screen. | what-changes | A choice that fails changes nothing on the screen |
| A configuration of another device shows a moment later if your own save still runs. If the server does not answer, that takes up to 30 seconds, the limit of a call. | what-changes | No configuration applies while a save runs |
| A client from before this change cannot save over a layout on a new server. Start it again after the update. | what-changes | A save names the version that it started from |
| A version for a line number in `mu layout insert`, `edit` and `delete`. The command prints the new plan, and a line can also be named by the id of its block. The guide says so. | what-changes | task 5.1 |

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
| 1 | plan | pass | 3e5145b6383c354267b2a0f6c87869545d8f1ba9 | 4978b82f16726d54adac001645a08eff946b12bec8993112393cad62a522051f | 749af78439ee | changes-requested | 13 | 0 | 0 | 0 |  |
| 2 | plan | check | 67ad0f548f3d0541f97a5ade1aea1b6f788e5572 | 2e18958fe521b2ef8862be077d1f02f1cd1dd1992c2a1de5530ff993bea514c5 | 749af78439ee | approve | 0 | 0 | 0 | 0 |  |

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
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/layout-editing/spec.md","Requirement: A new layout with a taken name waits for a confirmation"],"IF a save makes a new layout, and a layout with that name exists on the server, THEN the server SHALL keep that layout and the choice of the device."] | fixed | 67ad0f548f3d0541f97a5ade1aea1b6f788e5572 | 1 |  | severity? should-fix 0.61 | D6 picks the base by the name on the screen when the save goes out. A change of a built-in layout has put the new name on the screen by then, so the save takes a known version of that name and replaces the taken layout with no question. Example: the device laptop shows the layout laptop, the user runs /layout use default and then /pane hide tabs. D6 never removes the known version of laptop. |
| R-2 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/layout-editing/spec.md","Scenario: A change of a built-in layout"],"the screen shows the tabs, and a warning that contains `a layout named laptop exists`"] | fixed | 67ad0f548f3d0541f97a5ade1aea1b6f788e5572 | 1 |  |  | The table of D7 picks the warning of a conflict by the name on the screen, but at the result the screen already has the new name, or another world has the focus. A refused change of default then matches the first row and says that laptop changed on the server. D8 starts only after the second row, so no confirmation is possible. No decision keeps the fact that the save made a new name. |
| R-3 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D6: The core sends one write at a time"],"The base of a save is chosen when the save goes out, and not when the user makes the change"] | fixed | 67ad0f548f3d0541f97a5ade1aea1b6f788e5572 | 1 |  |  | D6 picks the base by the name on the screen when the save goes out, and no test moves the focus to a world with another layout while a save waits. Two quick changes of `mine` in alpha/aria, then a focus move to beta/bryn with the layout `chat`: at the send `mine` is not the name on the screen, so the rule gives no version, and the client's own second change is refused as a taken name. |
| R-4 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D6: The core sends one write at a time"],"A save under the name of the layout on the screen takes the known version of that name."] | fixed | 67ad0f548f3d0541f97a5ade1aea1b6f788e5572 | 1 |  | scope? deviates-design 0.68 | No test saves under a taken name whose version the client already knows. `save_as` puts the new name on the screen before the save goes out, so the rule of D6 finds the known version of `evening` from an entry of another world or from an earlier configuration. The save then replaces `evening` with no confirmation. |
| R-5 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D6: The core sends one write at a time"],"A layout that the core refuses as bad sets none, so a version and its content stay together."] | fixed | 67ad0f548f3d0541f97a5ade1aea1b6f788e5572 | 1 |  |  | D6 states that a configuration with a layout that the core refuses as bad sets no known version, and no task tests it. After such a reply for `mine`, the screen keeps the old content. If the core took the new version, the next save would replace the newer file from the old content, and the server would accept it. |
| R-6 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D6: The core sends one write at a time"],"and the answer to a save sets it"] | fixed | 67ad0f548f3d0541f97a5ade1aea1b6f788e5572 | 1 |  |  | No test makes a change between a refusal and the next configuration. The refusal carries the version of the file that exists, and D6 says that the answer to a save sets the known version. If the core takes the version of the conflict, the change again replaces the hand edit with the old content, and each planned test still passes, because the running-client test waits for the new rows first. |
| R-7 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/config-store/spec.md","Scenario: Each reply gives the same version"],"the layout of the screen, the layout of the entry and the row `mine` of the list have the same version"] | fixed | 67ad0f548f3d0541f97a5ade1aea1b6f788e5572 | 1 |  |  | The scenarios of the version are about the replies of `GetClientConfig`, `ListLayouts` and `EditLayout`, and tasks 1.2 and 1.3 test only `crates/mu-server/tests/store.rs`. That file reads `ClientConfig` and `Store`, and not the messages. The service fills the messages with `..Default::default()`, so a version that `named_layout` or the reply of an edit leaves out compiles and passes. |
| R-8 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/layout-editing/spec.md","Scenario: The layout changed after the warning"],"the same change a third time replaces it"] | fixed | 67ad0f548f3d0541f97a5ade1aea1b6f788e5572 | 1 |  |  | The last step of the scenario, that the same change a third time replaces the layout, has no planned assertion. Task 4.1 names an extra repeat only for its first test, and the two tests of this scenario are named for the refusal alone. A core that keeps the first version instead of the newer one asks for good and passes them. |
| R-9 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D9: No configuration applies while a write is out"],"It applies the next one also with the revision of the last one, and until then each store hash starts a call."] | fixed | 67ad0f548f3d0541f97a5ade1aea1b6f788e5572 | 1 |  | severity? should-fix 0.72 | After a save that another device took back, the store hash is the applied one again. If the one call after the hold then fails, ConfigFollow::failed asks for no new try, so the old change stays on the screen until some later store hash. Neither a scenario nor Not covered names this. |
| R-10 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D6: The core sends one write at a time"],"so a version and its content stay together"] | fixed | 67ad0f548f3d0541f97a5ade1aea1b6f788e5572 | 1 |  |  | The base of a save is always the version of the content that the change started from. Findings 1 to 4 are four inputs of this one rule over an unbounded order of inputs, and I3 and I4 check only the order and the hold. |
| R-11 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D3: The server compares directly before the write"],"none for a missing file, the bytes for a regular file, and the errors of today for a link to nothing and for a link to something else"] | fixed | 67ad0f548f3d0541f97a5ade1aea1b6f788e5572 | 1 |  | severity? should-fix 0.63 | A layout file that exists and that the server cannot read, such as one with mode 000, is in no scenario and not in `Not covered`. D3 lists a missing file, a regular file and two kinds of link. If the failed read gives none, a save with no version replaces the file, against I1. The rename needs no right to read the file. |
| R-12 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D9: No configuration applies while a write is out"],"After a save that the server took, the core owes the screen one configuration."] | fixed | 67ad0f548f3d0541f97a5ade1aea1b6f788e5572 | 1 |  | severity? should-fix 0.78 | The one call for the configuration after a save can fail while the newest store hash is the applied one, as after another device took the change back. `ConfigFollow::failed` then asks for no wait, so the core never asks again and the screen keeps a layout that the server does not hold. No scenario and no line of `Not covered` names it. |
| R-13 | 1 | 1 | suggestion | in-change |  | ["path","crates/mu-server/src/store.rs",1549] | fixed | 67ad0f548f3d0541f97a5ade1aea1b6f788e5572 | 1 |  | severity? should-fix 0.65 | A save of a new layout can write the layout file and then fail on the device file. The same change again then finds the layout `laptop` that the client itself wrote, and the warning asks to replace a layout that the user never made. `mu layout` ends with `--replace` in the same case. No artifact names it. |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/layout-versions/.openspec.yaml | 3ab7c0e11b97a06350604dab77e926e832d61b22 |  |
| openspec/changes/layout-versions/clarify.md | ffc711161176e903441d0f433a7a5ae916e6e4d7 |  |
| openspec/changes/layout-versions/design.md | 3a8ff3e66bef2ee4bd4b1ade2d9f189b3945b174 |  |
| openspec/changes/layout-versions/proposal.md | 6e782356aa342d8957e75b39459e0bdce3f9bb38 |  |
| openspec/changes/layout-versions/specs/client-model/spec.md | 37bd8a06077cc755cf6b9298af882e1099b28bb3 |  |
| openspec/changes/layout-versions/specs/config-store/spec.md | ae495926ec40fd1d3f172269f6bd04439cafbe2e |  |
| openspec/changes/layout-versions/specs/layout-editing/spec.md | d3d64dc983d233f426b47752835a7818f4307a88 |  |
| openspec/changes/layout-versions/tasks.md | sha256:47ff9047ea0317783f9be97e83b4a5f8a2c162391ff463f0072af16c69736fa8 |  |
