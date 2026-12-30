---
verdict: approve
phase: plan
reviewed_at: 2026-12-30T13:56:22+00:00
head: 3d208c033f3bb7a258eebdb7e3f7d1bfc3c4ebc1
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
| This change updates those requirements and scenarios to what `mu` does. | goal | mu config show prints the defaults of a table that the server does not send; A link to nothing under scripts counts by its name; A restored journal has the identity of its backup; A restore refuses a backup that fails its check; A restore reads a backup of the version 1; A failed step undoes the steps before it; A restart brings the worlds back |
| It changes no code, unless a scenario has no test. | goal | A link to nothing under scripts counts by its name |
| `config-store`: `mu config show` prints the defaults of the tables `seen` and `time-dividers` if an older server does not send them (#896). | what-changes | mu config show prints the defaults of a table that the server does not send |
| `world-config`: under `scripts`, a link to nothing counts by its name. `mu` ignores it, unless it has the name of a Lua file (#387). | what-changes | A link to nothing under scripts counts by its name |
| `world-config`: the requirement "The tables and arrays of a layer" gets the name "The tables of a layer", because a layer has no array at its top level (#470). | what-changes | none |
| `journal-backup`: the text says "id" and not "key" for the id of a world. The field `world_key` keeps its name (#1021). | what-changes | A restored journal has the identity of its backup; A restore refuses a backup that fails its check; A restore reads a backup of the version 1 |
| `world-rename`: the error of a failed undo says when the world itself is out of the server (#1021). | what-changes | A failed step undoes the steps before it |
| `server-process`: a world that the server was about to connect by itself comes back after a restart (#1021). | what-changes | A restart brings the worlds back |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

## Repeats

None.

## Accepted

| id | severity | disposition | reason | ticket |
|---|---|---|---|---|
| R-9 | should-fix | accepted | The owner wants a requirement that a reader understands with no other requirement, so the new requirement states the name rule itself. |  |

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | fae3404a0e3aae5020f9ae31b6d96e8c282f46d2 | 4e971051b60095e5e0605441866f19fa3bb53bb7965e32fb45a5c5d3d126f517 | b06fb5c32a01 | changes-requested | 12 | 0 | 0 | 0 |  |
| 2 | plan | check | 3d208c033f3bb7a258eebdb7e3f7d1bfc3c4ebc1 | 102f18685b1159e6535d3da3ec0afdc114958a3d50099f2907b92b2c1913a9c5 | ca2256699971 | approve | 0 | 0 | 0 | 0 |  |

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
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"`world-config`: the requirement \\"The tables and arrays of a layer\\" gets the name \\"The tables of a layer\\", because a layer has no array at its top level (#470)."] | fixed | 1f6b18a35a3b8ae0b16d2ab0714739752e8cf501 | 1 |  | severity? should-fix 0.75 | No ADDED or MODIFIED requirement and no read check of a task carries the new name of the layer requirement. The RENAMED section of the delta does make the rename, so the gap is the missing check in tasks.md and not the rename itself. |
| R-2 | 1 | 1 | should-fix | in-change | next-change | ["artifact",["design.md","Not covered"],"it is an entry that cannot be read, and the requirement \\"Each character file makes one world\\" makes it an error."] | fixed | 1f6b18a35a3b8ae0b16d2ab0714739752e8cf501 | 1 |  | severity? blocker 0.69 | The design cites the requirement "Each character file makes one world" for the path scripts alone, but that requirement makes every link to nothing an error. The new requirement ignores most links under scripts, so after the archive the spec holds two rules that contradict each other. |
| R-3 | 1 | 1 | should-fix | deviates-design | false-test | ["artifact",["design.md","D4: Two tests decide the restart scenario"],"A test of the whole scenario with a slow store needs a store that the binary does not have."] | fixed | 1f6b18a35a3b8ae0b16d2ab0714739752e8cf501 | 1 |  | scope? in-change 0.67 | D4 rejects a test of the whole restart scenario because the binary has no slow store. The binary reads op:// through a program that server.toml names, and a test of the binary already holds the password read of an autoconnect world open with the fake op. |
| R-4 | 1 | 1 | should-fix | in-change | next-change | ["artifact",["specs/world-config/spec.md","Requirement: A link to nothing under scripts counts by its name"],"THEN the server SHALL ignore the link, also in the place of the directory of a layer"] | fixed | 1f6b18a35a3b8ae0b16d2ab0714739752e8cf501 | 1 |  |  | The standing rule that every entry that cannot be read, such as a link to nothing, is an error has no exception for scripts, so after the archive two requirements of world-config give opposite results for scripts/global/.#a.lua. |
| R-5 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["tasks.md","2. The scenarios with a test"],"-E 'test(=a_restored_world_keeps_its_key)'`. Covers: A restored journal has the identity of its backup"] | fixed | 1f6b18a35a3b8ae0b16d2ab0714739752e8cf501 | 1 |  |  | Task 2.2 covers "A restored journal has the identity of its backup" but its command runs only the test of the world id, so the check passes with the scenario "The journal goes on after a restore" broken. |
| R-6 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["tasks.md","2. The scenarios with a test"],"the scenarios \\"A version 2 line with no world id\\", \\"A version 1 line with a world id\\" and \\"A world id with two names\\" pass"] | fixed | 1f6b18a35a3b8ae0b16d2ab0714739752e8cf501 | 1 |  |  | Task 2.3 covers "A restore refuses a backup that fails its check" but names tests for three of its seven scenarios. A changed text, A backup that ends early, A later version and A line that is not JSON have no named test. |
| R-7 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["tasks.md","2. The scenarios with a test"],"-E 'test(=an_undo_that_cannot_add_the_world_again)'`. Covers: A failed step undoes the steps before it"] | fixed | 1f6b18a35a3b8ae0b16d2ab0714739752e8cf501 | 1 |  |  | Task 2.5 covers "A failed step undoes the steps before it" but names a test for its two new scenarios only. The scenarios of the layer file, of the journal that refuses and of the undo that fails have no named test. |
| R-8 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["tasks.md","2. The scenarios with a test"],"-E 'test(=hand_connected_world_comes_back)'`. Covers: A restart brings the worlds back"] | fixed | 1f6b18a35a3b8ae0b16d2ab0714739752e8cf501 | 1 |  |  | Tasks 2.6 and 2.7 cover "A restart brings the worlds back" but no command runs a test of five of its scenarios: a world that waits, a world disconnected by hand, a new world, a bad record and a removed world. |
| R-9 | 1 | 1 | should-fix | in-change | drift | ["artifact",["specs/world-config/spec.md","Requirement: A link to nothing under scripts counts by its name"],"IF the name of a link to nothing under `scripts` starts with `.`, or does not end in `.lua` in any case, THEN the server SHALL ignore the link"] | accepted | ticket: none; reason: The owner wants a requirement that a reader understands with no other requirement, so the new requirement states the name rule itself. |  |  |  | The new link requirement of world-config states again the name rule by which the requirement 'A script is a file in the directory of its layer' ignores an entry under scripts. |
| R-10 | 1 | 1 | suggestion | in-change |  | ["artifact",["specs/config-store/spec.md","Requirement: mu config show prints the defaults of a table that the server does not send"],"its reply holds no table `seen` or no table `time-dividers`"] | fixed | 1f6b18a35a3b8ae0b16d2ab0714739752e8cf501 | 1 |  | severity? should-fix 0.66 | The requirement holds for a reply that lacks only one of the two tables, but the scenario and the test use a reply that lacks both. No artifact lists a reply with one table. |
| R-11 | 1 | 1 | suggestion | in-change |  | ["artifact",["specs/world-config/spec.md","Requirement: A link to nothing under scripts counts by its name"],"A link to nothing is a symbolic link to a path that does not exist."] | fixed | 1f6b18a35a3b8ae0b16d2ab0714739752e8cf501 | 1 |  | scope? beyond-scope 0.70 | Under scripts, mu also ignores a link that it cannot follow for another reason than a missing path. A link at scripts/games/alpha to a directory that the user cannot read drops the scripts of the game with no message, and no artifact lists it. |
| R-12 | 1 | 1 | suggestion | in-change |  | ["artifact",["specs/server-process/spec.md","Requirement: A restart brings the worlds back"],"A world that the server was about to connect by itself SHALL count as not disconnected."] | fixed | 1f6b18a35a3b8ae0b16d2ab0714739752e8cf501 | 1 |  |  | A world that the server is about to connect counts as not disconnected here, and the force rule of the same spec refuses a stop or a restart for a world that is not disconnected. mu does not count such a world for the force rule, and no artifact says so for mu server stop. |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/change-spec-config-journal/.openspec.yaml | 1ccef7431f2c4b0468bd9759a8eb1b46b3b6d120 |  |
| openspec/changes/change-spec-config-journal/clarify.md | 87ebc85ebe718456dde0621e00bed7bc007e8e9e |  |
| openspec/changes/change-spec-config-journal/design.md | 906cb3ee030b1eecd2c05971e359f5dbcbeec8f5 |  |
| openspec/changes/change-spec-config-journal/explore.md | 01d32034bbf362ef821c61ede874b8c2ef4c2124 |  |
| openspec/changes/change-spec-config-journal/proposal.md | f491f2e321eeb3b9e3d58bb801bed7e359a9ef81 |  |
| openspec/changes/change-spec-config-journal/specs/config-store/spec.md | a4c13688a2900588521c9d5b48b842fb882f05af |  |
| openspec/changes/change-spec-config-journal/specs/journal-backup/spec.md | 7591ffd62f8d367c6ab2642f5595d88f68d9fdb8 |  |
| openspec/changes/change-spec-config-journal/specs/server-process/spec.md | b312017cbe82be185eef7d77053e7aa3148ce507 |  |
| openspec/changes/change-spec-config-journal/specs/world-config/spec.md | 30645955a3d5114d8ba06849bf150de3cc25cdcd |  |
| openspec/changes/change-spec-config-journal/specs/world-rename/spec.md | 241544871cadd3704e35bcb6645be29b11063a75 |  |
| openspec/changes/change-spec-config-journal/tasks.md | sha256:06b21d208bbdf513ee2018d7481a9353a0ea8d7752dde184e6261467fb5f54a5 |  |
